use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::scroll::ScrollableElement;

use super::*;
use crate::ui::{theme, widgets};

impl LoaderApp {
    fn set_antiban_tasks(&mut self, ids: &[&str], on: bool) {
        for id in ids {
            self.settings.antiban.set_task(id, on);
        }
        let off = self.settings.antiban.tasks_off.clone();
        for run in self.runs.iter_mut().filter(|run| run.script.is_some()) {
            if !run.is_running() || run.antiban_sent.tasks_off == off {
                continue;
            }
            let mut config = run.antiban_sent.clone();
            config.tasks_off = off.clone();
            match run.send(|script| script.push_antiban(&config)) {
                Ok(()) => {
                    run.antiban_sent = config;
                    run.info("Antiban tasks updated.");
                }
                Err(error) => run.error(error),
            }
        }
    }

    pub(super) fn render_antiban(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let config = &self.settings.antiban;
        let groups =
            injector::antiban::TASK_GROUPS
                .iter()
                .enumerate()
                .map(|(index, &(group, tasks))| {
                    let ids: Vec<&'static str> = tasks.iter().map(|&(id, _)| id).collect();
                    let all_on = ids.iter().all(|id| config.task_on(id));
                    let toggles = tasks
                        .iter()
                        .map(|&(id, label)| {
                            Checkbox::new(id)
                                .label(label)
                                .checked(config.task_on(id))
                                .on_click(cx.listener(move |app, on: &bool, _, cx| {
                                    app.set_antiban_tasks(&[id], *on);
                                    cx.notify();
                                }))
                        })
                        .collect();
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme::LINE_GAP)
                        .child(
                            Checkbox::new(("antiban-group", index))
                                .label(group)
                                .checked(all_on)
                                .on_click(cx.listener(move |app, on: &bool, _, cx| {
                                    app.set_antiban_tasks(&ids, *on);
                                    cx.notify();
                                })),
                        )
                        .child(div().pl(px(24.0)).child(shared::two_columns(toggles)))
                });
        let body = div()
            .flex()
            .flex_col()
            .gap(theme::LINE_GAP)
            .child(widgets::heading("Antiban"))
            .child(widgets::weak(
                "The small things scripts do now and then besides their work. Turning one off applies to every script, running ones included. The more you keep on the better.",
            ))
            .child(div().mt(px(6.0)).flex().flex_col().gap(px(16.0)).children(groups));
        div()
            .id("antiban-page")
            .size_full()
            .min_h_0()
            .overflow_y_scrollbar()
            .child(body.pr(px(12.0)))
            .into_any_element()
    }
}

#[cfg(test)]
pub(super) fn snapshots() -> Vec<super::snapshots::State> {
    vec![
        ("antiban", |app| app.page = Page::Antiban),
        ("antiban-some-off", |app| {
            app.page = Page::Antiban;
            for id in [
                "random_chat_tab",
                "toggle_chat_tab",
                "random_chat_tab_state",
                "swivel",
            ] {
                app.settings.antiban.set_task(id, false);
            }
        }),
    ]
}
