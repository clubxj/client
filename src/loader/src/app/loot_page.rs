use gpui_kit::SharedString;

use super::*;
use crate::earnings::{self, Row, Section};
use crate::ui::{theme, widgets};
use crate::xp::thousands;

const QUANTITY_WIDTH: f32 = 92.0;
const EACH_WIDTH: f32 = 84.0;
const WORTH_WIDTH: f32 = 100.0;
const SECTION_WIDTH: f32 = 500.0;
const ROW_PADDING: f32 = 6.0;

fn gp(worth: i64) -> String {
    format!("{} gp", thousands(worth))
}

fn each_text(each: f64) -> String {
    if each < 100.0 && each != each.round() {
        format!("{each:.1}")
    } else {
        thousands(each.round() as i64)
    }
}

fn cell(width: f32, text: impl Into<SharedString>) -> Div {
    div()
        .flex_none()
        .w(px(width))
        .text_right()
        .child(text.into())
}

fn total(label: &'static str, worth: i64, time: Duration, color: gpui_kit::Rgba) -> Div {
    let rate = earnings::per_hour(worth, time).map_or_else(|| "-".into(), gp);
    widgets::card()
        .flex_1()
        .min_w(px(150.0))
        .flex()
        .flex_col()
        .child(widgets::weak(label))
        .child(
            div()
                .text_size(theme::HEADING)
                .text_color(color)
                .child(gp(worth)),
        )
        .child(widgets::weak(format!("{rate} per hour")))
}

impl LoaderApp {
    fn loot_row(&mut self, side: &'static str, index: usize, row: &Row) -> Stateful<Div> {
        let picture = self
            .icons
            .image(crate::icons::Key::item(row.id, row.look, false));
        let value = |value: Option<String>| value.unwrap_or_else(|| "-".into());
        widgets::striped(
            div()
                .id((side, index))
                .flex()
                .items_center()
                .gap(theme::ITEM_GAP)
                .px(px(ROW_PADDING))
                .child(crate::icons::slot(picture, &row.name))
                .child(div().flex_1().min_w_0().truncate().child(row.name.clone()))
                .child(cell(QUANTITY_WIDTH, row.quantity.clone()))
                .child(cell(EACH_WIDTH, value(row.each.map(each_text))).text_color(theme::FG_DARK))
                .child(cell(WORTH_WIDTH, value(row.worth.map(thousands)))),
            index,
        )
        .when(
            row.worth.is_none() && self.prices.prices.is_some(),
            |this| {
                this.tooltip(widgets::tooltip(
                    "This item isn't traded on the Grand Exchange, so it isn't in the totals.",
                ))
            },
        )
    }

    fn loot_section(
        &mut self,
        side: &'static str,
        color: gpui_kit::Rgba,
        empty: &'static str,
        section: &Section,
    ) -> Div {
        let heads = div()
            .flex()
            .items_center()
            .gap(theme::ITEM_GAP)
            .px(px(ROW_PADDING))
            .text_color(theme::COMMENT)
            .child(div().flex_1().child("Item"))
            .child(cell(QUANTITY_WIDTH, "Quantity"))
            .child(cell(EACH_WIDTH, "Price"))
            .child(cell(WORTH_WIDTH, "Total"));
        let rows: Vec<Stateful<Div>> = section
            .rows
            .iter()
            .enumerate()
            .map(|(index, row)| self.loot_row(side, index, row))
            .collect();
        let body = if rows.is_empty() {
            div()
                .px(px(ROW_PADDING))
                .child(widgets::weak(empty))
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .child(heads)
                .children(rows)
                .into_any_element()
        };
        div()
            .flex_grow(1.0)
            .flex_shrink(1.0)
            .flex_basis(px(SECTION_WIDTH))
            .min_w_0()
            .flex()
            .flex_col()
            .gap(theme::LINE_GAP)
            .child(widgets::strong(side).text_color(color))
            .child(body)
    }

    pub(super) fn render_loot(&mut self) -> Div {
        let Some(run) = self.run() else {
            return div();
        };
        let time = run.whole_seconds();
        let Some(report) = run.loot.clone() else {
            return widgets::weak(if run.is_running() {
                "Waiting for the first read of the client's items. A script on an older client release doesn't report them."
            } else {
                "This run reported no items."
            });
        };
        if self.prices.want(Instant::now()) {
            self.wake.wake();
        }
        let prices = self.prices.prices.clone();
        let earnings = earnings::earnings(&report, prices.as_deref());
        let net = earnings.net();
        let net_color = match net {
            0 => theme::FG,
            1.. => theme::GREEN,
            _ => theme::RED,
        };
        let mut notes: Vec<String> = report
            .held
            .iter()
            .map(|held| {
                let plural = if held.items == 1 { "kind" } else { "kinds" };
                format!(
                    "{} {plural} of items in the {} count as neither earned nor spent yet.",
                    held.items, held.place
                )
            })
            .collect();
        if !report.unseen.is_empty() {
            notes.push(format!(
                "Not opened in this run: {}. Changes there show after the first opening.",
                report.unseen.join(", ")
            ));
        }
        let error = match (&prices, &self.prices.error) {
            (None, Some(error)) => Some(widgets::error(format!("No prices: {error}"))),
            (None, None) => Some(widgets::weak("Loading prices...")),
            _ => None,
        };
        let totals = div()
            .flex()
            .flex_wrap()
            .gap(theme::ITEM_GAP)
            .child(total("Earned", earnings.earned.worth, time, theme::GREEN))
            .child(total("Spent", earnings.spent.worth, time, theme::RED))
            .child(total("Net", net, time, net_color));
        let earned = self.loot_section("Earned", theme::GREEN, "Nothing earned.", &earnings.earned);
        let spent = self.loot_section("Spent", theme::RED, "Nothing spent.", &earnings.spent);
        if self.icons.due(Instant::now()) {
            self.wake.wake();
        }
        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(totals)
            .children(error)
            .children(notes.into_iter().map(widgets::weak))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_start()
                    .gap(px(24.0))
                    .child(earned)
                    .child(spent),
            )
    }
}
