use std::time::{Duration, Instant};

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    App, Div, InteractiveElement, IntoElement, ParentElement, Pixels, Size,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};
use injector::antiban::{Break, Config, Sleep};
use injector::form::BreakPlan;

use crate::app::ICON_CLEAR;
use crate::ui::fields::{self, NumberField, Range, TextField};
use crate::ui::theme;
use crate::ui::widgets;

#[derive(Default)]
pub struct BreaksTracker {
    plan: Option<(BreakPlan, Instant)>,
}

pub struct BreakRow {
    pub remaining: Duration,
    pub length: Duration,
    pub at: Option<u32>,
    pub index: u32,
}

pub struct ActiveRow {
    pub kind: String,
    pub remaining: Duration,
}

pub struct BreaksView {
    pub breaks: Vec<BreakRow>,
    pub sleeps: Vec<BreakRow>,
    pub active: Option<ActiveRow>,
}

fn ms(value: f64) -> Duration {
    Duration::from_millis(value.max(0.0).round() as u64)
}

impl BreaksTracker {
    pub fn update(&mut self, plan: BreakPlan, at: Instant) {
        self.plan = Some((plan, at));
    }

    pub fn view(&self, at: Instant) -> Option<BreaksView> {
        let (plan, received) = self.plan.as_ref()?;
        let passed = at.saturating_duration_since(*received);
        let counting = if plan.active.is_some() {
            Duration::ZERO
        } else {
            passed
        };
        let rows = |list: &[injector::form::PlannedBreak]| {
            let mut rows: Vec<BreakRow> = list
                .iter()
                .map(|item| BreakRow {
                    remaining: ms(item.remaining).saturating_sub(counting),
                    length: ms(item.length),
                    at: item.at.map(|secs| secs.rem_euclid(86400.0) as u32),
                    index: item.index,
                })
                .collect();
            rows.sort_by_key(|row| row.remaining);
            rows
        };
        Some(BreaksView {
            breaks: rows(&plan.breaks),
            sleeps: rows(&plan.sleeps),
            active: plan.active.as_ref().map(|a| ActiveRow {
                kind: a.kind.clone(),
                remaining: ms(a.remaining).saturating_sub(passed),
            }),
        })
    }
}

const MINUTE_MS: f64 = 60_000.0;
const HOUR_MS: f64 = 3_600_000.0;

pub type WithConfig = Rc<dyn Fn(&mut App, &mut dyn FnMut(&mut Config))>;

pub struct Ui {
    with: WithConfig,
    numbers: HashMap<(usize, usize), NumberField>,
    time: Option<TextField>,
    size: Rc<Cell<Size<Pixels>>>,
}

impl Ui {
    pub fn new(with: impl Fn(&mut App, &mut dyn FnMut(&mut Config)) + 'static) -> Self {
        Self {
            with: Rc::new(with),
            numbers: HashMap::new(),
            time: None,
            size: Rc::default(),
        }
    }

    fn change(&self, change: impl Fn(&mut Config) + 'static) -> impl Fn(&mut App) + 'static {
        let with = self.with.clone();
        move |cx| with(cx, &mut |config| change(config))
    }
}

const SLEEP_ROW: usize = usize::MAX;

#[derive(Clone, Copy)]
struct Number {
    scale: f64,
    range: Range,
    suffix: &'static str,
    width: f32,
}

impl Number {
    const fn new(scale: f64, min: f64, max: f64, suffix: &'static str, width: f32) -> Self {
        Self {
            scale,
            width,
            range: Range {
                min,
                max,
                step: 1.0,
                integer: false,
            },
            suffix,
        }
    }
}

const INTERVAL: Number = Number::new(MINUTE_MS, 1.0, 1440.0, " min", MINUTES_WIDTH);
const LENGTH: Number = Number::new(MINUTE_MS, 1.0, 1440.0, " min", MINUTES_WIDTH);
const PERCENT: Number = Number::new(0.01, 0.0, 100.0, "%", PERCENT_WIDTH);
const SLEEP_LENGTH: Number = Number::new(HOUR_MS, 0.1, 24.0, " h", MINUTES_WIDTH);

type Field = fn(&mut Config, usize) -> Option<&mut Option<f64>>;

#[allow(clippy::too_many_arguments)]
fn number(
    ui: &mut Ui,
    at: (usize, usize),
    value: f64,
    number: Number,
    enabled: bool,
    field: impl Fn(&mut Config) -> Option<&mut f64> + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let with = ui.with.clone();
    let input = ui.numbers.entry(at).or_insert_with(|| {
        NumberField::new(
            number.range,
            move |shown, _, cx| {
                with(cx, &mut |config| {
                    if let Some(value) = field(config) {
                        *value = shown * number.scale;
                    }
                })
            },
            window,
            cx,
        )
    });
    input.sync(value / number.scale, window, cx);
    div().child(
        input
            .input(enabled)
            .stepper(false)
            .suffix(div().text_color(theme::COMMENT).child(number.suffix))
            .w(px(number.width)),
    )
}

#[allow(clippy::too_many_arguments)]
fn auto_number(
    ui: &mut Ui,
    at: (usize, usize),
    value: Option<f64>,
    manual: f64,
    number_of: Number,
    enabled: bool,
    field: Field,
    stacked: bool,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let row = at.0;
    let with = ui.with.clone();
    let auto = fields::checkbox(
        format!("auto-{}-{}", at.0, at.1),
        "Auto",
        value.is_none(),
        enabled,
        move |auto, cx| {
            with(cx, &mut |config| {
                if let Some(value) = field(config, row) {
                    *value = if auto { None } else { Some(manual) };
                }
            });
        },
    )
    .tooltip("Picked from the account's biometrics");
    div()
        .flex()
        .map(|this| {
            if stacked {
                this.flex_col().items_start().gap(px(2.0))
            } else {
                this.items_center().gap(theme::ITEM_GAP)
            }
        })
        .child(auto)
        .when_some(value, |this, value| {
            this.child(number(
                ui,
                at,
                value,
                number_of,
                enabled,
                move |config| field(config, row).and_then(Option::as_mut),
                window,
                cx,
            ))
        })
}

const VISIBLE_ROWS: usize = 5;
const MINUTES_WIDTH: f32 = 80.0;
const PERCENT_WIDTH: f32 = 64.0;
const AUTO_WIDTH: f32 = 48.0;
const CHANCE_WIDTH: f32 = AUTO_WIDTH + 8.0 + PERCENT_WIDTH;
const STACKED_CHANCE_WIDTH: f32 = PERCENT_WIDTH;
const COLUMN_GAP: f32 = 12.0;
const REMOVE_LABEL: &str = "Remove";

fn table_width(chance: f32, remove: Pixels) -> Pixels {
    px(2.0 * MINUTES_WIDTH + 2.0 * chance + 4.0 * COLUMN_GAP) + remove
}

pub fn header() -> Div {
    div()
        .mt(px(6.0))
        .child("Breaks are short pauses taken every so often; sleeps are long ones at night.")
}

fn section_bar(ui: &Ui, enabled: bool, what: &str, field: fn(&mut Config) -> &mut bool) -> Div {
    let change = ui.with.clone();
    div().mb(px(4.0)).child(
        fields::checkbox(
            ("section-enabled", what.len()),
            "Enabled",
            enabled,
            true,
            move |on, cx| change(cx, &mut |config| *field(config) = on),
        )
        .tooltip(format!("Off means no {what} are taken")),
    )
}

fn reset_button(
    ui: &Ui,
    what: &'static str,
    enabled: bool,
    reset: fn(&mut Config),
) -> impl IntoElement {
    let reset = ui.change(reset);
    widgets::button(("reset", what.len()), "Reset", enabled, move |_, _, cx| {
        reset(cx)
    })
    .tooltip(widgets::tooltip(format!(
        "Put the {what} back to the defaults"
    )))
}

fn break_field(config: &mut Config, row: usize, column: usize) -> Option<&mut f64> {
    let b = config.breaks.get_mut(row)?;
    match column {
        0 => Some(&mut b.interval),
        _ => Some(&mut b.length),
    }
}

fn break_randomness(config: &mut Config, row: usize) -> Option<&mut Option<f64>> {
    Some(&mut config.breaks.get_mut(row)?.randomness)
}

fn break_logout(config: &mut Config, row: usize) -> Option<&mut Option<f64>> {
    Some(&mut config.breaks.get_mut(row)?.logout_chance)
}

fn sleep_length(config: &mut Config, _: usize) -> Option<&mut Option<f64>> {
    Some(&mut config.sleeps.first_mut()?.length)
}

fn sleep_randomness(config: &mut Config, _: usize) -> Option<&mut Option<f64>> {
    Some(&mut config.sleeps.first_mut()?.randomness)
}

fn sleep_logout(config: &mut Config, _: usize) -> Option<&mut Option<f64>> {
    Some(&mut config.sleeps.first_mut()?.logout_chance)
}

fn cell(width: f32, child: impl IntoElement) -> Div {
    div()
        .flex_1()
        .min_w(px(width))
        .flex()
        .items_center()
        .child(child)
}

pub fn breaks_editor(config: &mut Config, ui: &mut Ui, window: &mut Window, cx: &mut App) -> Div {
    let enabled = config.breaks_enabled;
    let bar = section_bar(ui, enabled, "breaks", |config| &mut config.breaks_enabled);
    ui.numbers
        .retain(|&(row, _), _| row == SLEEP_ROW || row < config.breaks.len());
    let labelled_remove = widgets::icon_button_width(window, &[(ICON_CLEAR, REMOVE_LABEL)]);
    let icon_remove = widgets::icon_only_width(window, &[ICON_CLEAR]);
    let measured = ui.size.get().width;
    let compact = measured >= table_width(STACKED_CHANCE_WIDTH, icon_remove)
        && measured < table_width(CHANCE_WIDTH, labelled_remove);
    let (chance_width, remove_width) = if compact {
        (STACKED_CHANCE_WIDTH, icon_remove)
    } else {
        (CHANCE_WIDTH, labelled_remove)
    };
    let row_height = if compact {
        theme::interact_height() * 2.0 + px(8.0)
    } else {
        theme::row_height()
    };
    let line = || div().flex().items_center().gap(px(COLUMN_GAP));
    let head = ["Every", "Length", "Randomness", "Log out"]
        .into_iter()
        .zip([MINUTES_WIDTH, MINUTES_WIDTH, chance_width, chance_width])
        .fold(line().h(theme::row_height()), |head, (label, width)| {
            head.child(cell(width, widgets::strong(label)))
        })
        .child(div().flex_none().w(remove_width));
    let mut body = div().flex().flex_col();
    for (i, b) in config.breaks.iter().enumerate() {
        let remove = ui.change(move |config| {
            if i < config.breaks.len() {
                config.breaks.remove(i);
            }
        });
        let remove_button = if compact {
            widgets::icon_only_button(
                ("remove-break", i),
                ICON_CLEAR,
                remove_width,
                enabled,
                move |_, _, cx| remove(cx),
            )
            .tooltip(widgets::tooltip(REMOVE_LABEL))
        } else {
            widgets::icon_button(
                ("remove-break", i),
                ICON_CLEAR,
                REMOVE_LABEL,
                remove_width,
                enabled,
                move |_, _, cx| remove(cx),
            )
        };
        let row = line()
            .h(row_height)
            .when(i % 2 == 1, |this| this.bg(theme::BG_FLOAT))
            .child(cell(
                MINUTES_WIDTH,
                number(
                    ui,
                    (i, 0),
                    b.interval,
                    INTERVAL,
                    enabled,
                    move |config| break_field(config, i, 0),
                    window,
                    cx,
                ),
            ))
            .child(cell(
                MINUTES_WIDTH,
                number(
                    ui,
                    (i, 1),
                    b.length,
                    LENGTH,
                    enabled,
                    move |config| break_field(config, i, 1),
                    window,
                    cx,
                ),
            ))
            .child(cell(
                chance_width,
                auto_number(
                    ui,
                    (i, 2),
                    b.randomness,
                    0.33,
                    PERCENT,
                    enabled,
                    break_randomness,
                    compact,
                    window,
                    cx,
                ),
            ))
            .child(cell(
                chance_width,
                auto_number(
                    ui,
                    (i, 3),
                    b.logout_chance,
                    0.05,
                    PERCENT,
                    enabled,
                    break_logout,
                    compact,
                    window,
                    cx,
                ),
            ))
            .child(remove_button);
        body = body.child(row);
    }
    let add = ui.change(|config| {
        config.breaks.push(Break {
            interval: 60.0 * MINUTE_MS,
            length: 5.0 * MINUTE_MS,
            randomness: None,
            logout_chance: None,
        })
    });
    let body_height =
        VISIBLE_ROWS as f32 * (f32::from(theme::row_height()) + f32::from(theme::LINE_GAP));
    let table = div()
        .flex()
        .flex_col()
        .min_w(table_width(chance_width, remove_width))
        .child(head)
        .child(
            div()
                .id("breaks-edit")
                .h(px(body_height))
                .overflow_y_scrollbar()
                .child(body),
        );
    div()
        .relative()
        .flex()
        .flex_col()
        .child(widgets::measure(ui.size.clone()))
        .child(bar)
        .child(
            div()
                .id("breaks-table")
                .w_full()
                .overflow_x_scrollbar()
                .child(table),
        )
        .child(
            div()
                .mt(px(8.0))
                .flex()
                .items_center()
                .justify_between()
                .child(widgets::button(
                    "add-break",
                    "Add break",
                    enabled,
                    move |_, _, cx| add(cx),
                ))
                .child(reset_button(ui, "breaks", enabled, |config| {
                    config.breaks = Config::default().breaks
                })),
        )
}

pub fn sleeps_editor(config: &mut Config, ui: &mut Ui, window: &mut Window, cx: &mut App) -> Div {
    let enabled = config.sleeps_enabled;
    let bar = section_bar(ui, enabled, "sleeps", |config| &mut config.sleeps_enabled);
    if config.sleeps.is_empty() {
        config.sleeps.push(Sleep::default());
    }
    let s = &config.sleeps[0];
    let set_time = ui.with.clone();
    let time_field = ui.time.get_or_insert_with(|| {
        TextField::new(
            "",
            move |typed, cx| {
                set_time(cx, &mut |config| {
                    if let Some(sleep) = config.sleeps.first_mut() {
                        sleep.time = Some(typed.clone());
                    }
                })
            },
            window,
            cx,
        )
    });
    let time = s.time.clone();
    if let Some(time) = &time {
        time_field.sync(time, window, cx);
    }
    let bad = time
        .as_deref()
        .is_some_and(|time| injector::antiban::parse_time(time).is_none());
    let time_input = time.is_some().then(|| {
        div()
            .id("sleep-time")
            .tooltip(widgets::tooltip("HH:MM or HH:MM:SS"))
            .child(
                time_field
                    .input(enabled)
                    .w(px(60.0))
                    .when(bad, |this| this.text_color(theme::RED)),
            )
    });
    let with = ui.with.clone();
    let auto_time = fields::checkbox(
        "sleep-auto-time",
        "Auto",
        time.is_none(),
        enabled,
        move |auto, cx| {
            with(cx, &mut |config| {
                if let Some(sleep) = config.sleeps.first_mut() {
                    sleep.time = if auto { None } else { Some("23:00".into()) };
                }
            });
        },
    )
    .tooltip("The account's usual bedtime");
    let (length, randomness, logout) = (s.length, s.randomness, s.logout_chance);
    let label = |text: &'static str| {
        div()
            .h(px(f32::from(theme::interact_height())))
            .flex()
            .items_center()
            .child(text)
    };
    let grid = div()
        .grid()
        .grid_cols_max_content(2)
        .gap_x(px(12.0))
        .gap_y(px(6.0))
        .items_center()
        .child(label("At"))
        .child(
            div()
                .flex()
                .items_center()
                .gap(theme::ITEM_GAP)
                .child(auto_time)
                .children(time_input),
        )
        .child(label("Length"))
        .child(auto_number(
            ui,
            (SLEEP_ROW, 0),
            length,
            8.0,
            SLEEP_LENGTH,
            enabled,
            sleep_length,
            false,
            window,
            cx,
        ))
        .child(label("Randomness"))
        .child(auto_number(
            ui,
            (SLEEP_ROW, 1),
            randomness,
            0.1,
            PERCENT,
            enabled,
            sleep_randomness,
            false,
            window,
            cx,
        ))
        .child(label("Log out"))
        .child(auto_number(
            ui,
            (SLEEP_ROW, 2),
            logout,
            0.8,
            PERCENT,
            enabled,
            sleep_logout,
            false,
            window,
            cx,
        ));
    div()
        .flex()
        .flex_col()
        .items_start()
        .child(bar)
        .child(grid)
        .child(
            div()
                .mt(px(8.0))
                .child(reset_button(ui, "sleeps", enabled, |config| {
                    config.sleeps = Config::default().sleeps
                })),
        )
}

pub fn clock(secs: u32) -> String {
    format!("{:02}:{:02}", secs / 3600 % 24, secs / 60 % 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    use injector::form::{ActiveBreak, PlannedBreak};

    fn planned(remaining: f64, at: Option<f64>) -> PlannedBreak {
        PlannedBreak {
            remaining,
            length: 60_000.0,
            at,
            index: 0,
        }
    }

    #[test]
    fn counts_down_between_reports() {
        let start = Instant::now();
        let mut tracker = BreaksTracker::default();
        assert!(tracker.view(start).is_none());
        let plan = BreakPlan {
            breaks: vec![planned(90_000.0, None), planned(10_000.0, None)],
            sleeps: vec![planned(5_000.0, Some(90_000.0))],
            active: None,
        };
        tracker.update(plan, start);
        let view = tracker.view(start + Duration::from_secs(4)).unwrap();
        assert_eq!(view.breaks[0].remaining, Duration::from_secs(6));
        assert_eq!(view.breaks[1].remaining, Duration::from_secs(86));
        assert_eq!(view.sleeps[0].remaining, Duration::from_secs(1));
        assert_eq!(view.sleeps[0].at, Some(3600 * 25 % 86400));
        assert_eq!(
            tracker
                .view(start + Duration::from_secs(60))
                .unwrap()
                .sleeps[0]
                .remaining,
            Duration::ZERO
        );
    }

    #[test]
    fn a_break_in_progress_freezes_the_rest() {
        let start = Instant::now();
        let mut tracker = BreaksTracker::default();
        let active = ActiveBreak {
            kind: "break".into(),
            remaining: 30_000.0,
        };
        tracker.update(
            BreakPlan {
                breaks: vec![planned(10_000.0, None)],
                sleeps: vec![],
                active: Some(active),
            },
            start,
        );
        let view = tracker.view(start + Duration::from_secs(5)).unwrap();
        assert_eq!(view.breaks[0].remaining, Duration::from_secs(10));
        assert_eq!(view.active.unwrap().remaining, Duration::from_secs(25));
        tracker = Default::default();
        assert!(tracker.view(start).is_none());
    }

    #[test]
    fn formats_the_time_of_day() {
        assert_eq!(clock(3600 * 3 + 60 * 7 + 59), "03:07");
    }
}
