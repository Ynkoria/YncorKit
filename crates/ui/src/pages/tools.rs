use crate::main_window::{Job, JobState, MainWindow, Page};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use std::sync::Arc;
use yncorkit_actions::{Action, Outcome};
use yncorkit_plugins::Plugin;

struct Group {
    name: &'static str,
    actions: &'static [Action],
}

const GROUPS: [Group; 3] = [
    Group {
        name: "internet",
        actions: &[Action::DnsCache, Action::Proxy],
    },
    Group {
        name: "store",
        actions: &[Action::StoreDownloads, Action::StoreCache],
    },
    Group {
        name: "screen",
        actions: &[Action::Explorer, Action::Display],
    },
];

type Shortcut = (&'static str, Page, fn() -> Svg);

const SHORTCUTS: [Shortcut; 3] = [
    ("speed", Page::Speed, || icon!("speed")),
    ("internet", Page::Tools, || icon!("globe")),
    ("cleaning", Page::Cleanup, || icon!("clean")),
];

pub fn action_icon(action: Action) -> Svg {
    match action {
        Action::DnsCache => icon!("globe"),
        Action::Proxy => icon!("route"),
        Action::Explorer => icon!("window"),
        Action::Display => icon!("display"),
        Action::StoreCache => icon!("store"),
        Action::StoreDownloads => icon!("download"),
        Action::NameLookup => icon!("globe"),
        Action::PrintQueue | Action::StartServices(_) => icon!("solve"),
    }
}

impl MainWindow {
    pub fn shortcuts(&self, cx: &mut Context<Self>) -> Option<Div> {
        let mut cards = Vec::new();
        for (name, page, icon) in SHORTCUTS {
            let heading = self.text(&format!("shortcut.{name}.title"));
            let description = self.text(&format!("shortcut.{name}.description"));
            if self.matches_search(&[heading.clone(), description.clone()], cx) {
                let card = panel()
                    .id(name)
                    .role(Role::Button)
                    .aria_label(heading.clone())
                    .tab_index(0)
                    .flex()
                    .flex_1()
                    .flex_basis(px(0.))
                    .min_w_0()
                    .items_center()
                    .gap(px(12.))
                    .px(px(14.))
                    .py(px(9.))
                    .cursor_pointer()
                    .hover(|style| style.border_color(faded(accent_color(), 0x99)))
                    .focus_visible(|style| style.border_color(rgb(accent_color())))
                    .child(icon().size(px(20.)).text_color(rgb(highlight_color())))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(title(14.5, heading).truncate())
                            .child(muted(12.5).truncate().child(description)),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| this.go_to(page, cx)));
                cards.push(card);
            }
        }
        (!cards.is_empty())
            .then(|| div().flex().flex_shrink_0().gap(px(14.)).children(cards))
    }

    pub fn tools(&self, cx: &mut Context<Self>) -> Vec<Div> {
        GROUPS
            .iter()
            .filter_map(|group| self.tool_group(group, cx))
            .collect::<Vec<_>>()
            .into_iter()
            .chain(self.cleaning_group(cx))
            .collect()
    }

    fn tool_group(&self, group: &Group, cx: &mut Context<Self>) -> Option<Div> {
        let shown: Vec<_> = group
            .actions
            .iter()
            .copied()
            .filter(|action| {
                let texts = ["title", "description"]
                    .map(|area| self.text(&format!("tool.{}.{area}", action.name())));
                self.matches_search(&texts, cx)
            })
            .collect();
        if shown.is_empty() {
            return None;
        }
        let rows: Vec<_> = shown
            .into_iter()
            .enumerate()
            .map(|(index, action)| self.tool_row(action, index == 0, cx))
            .collect();
        Some(self.titled_rows(group.name, rows))
    }

    fn titled_rows(&self, name: &str, rows: Vec<Div>) -> Div {
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(8.))
            .child(title(15., self.text(&format!("tools.{name}"))))
            .child(panel().children(rows))
    }

    fn cleaning_group(&self, cx: &mut Context<Self>) -> Option<Div> {
        let mut rows = Vec::new();
        for plugin in &self.plugins {
            let texts = ["title", "description"].map(|area| self.plugin_text(plugin, area));
            if self.matches_search(&texts, cx) {
                rows.push(self.cleaning_row(plugin, texts, rows.is_empty(), cx));
            }
        }
        (!rows.is_empty()).then(|| self.titled_rows("cleaning", rows))
    }

    fn cleaning_row(
        &self,
        plugin: &Arc<Plugin>,
        [heading, description]: [SharedString; 2],
        first: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let id = SharedString::from(plugin.manifest.id.clone());
        let chosen = plugin.clone();
        let open = button(id, ButtonKind::Plain, None, self.text("tools.open")).on_click(
            cx.listener(move |this, _, _, cx| {
                if this.cleanup.is_none() {
                    this.scan_disk(chosen.clone(), cx);
                }
                this.go_to(Page::Cleanup, cx);
            }),
        );
        list_row(first)
            .child(svg().data(&plugin.icon).size(px(20.)).text_color(rgb(highlight_color())))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(title(14.5, heading))
                    .child(muted(12.5).child(description)),
            )
            .child(open)
    }

    fn tool_row(&self, action: Action, first: bool, cx: &mut Context<Self>) -> Div {
        let name = action.name();
        let running = self.jobs.is_running(action);
        let run_text = self.text(if running { "tools.running" } else { "tools.run" });
        let run = button(name, ButtonKind::Plain, None, run_text)
            .when(running, |button| button.opacity(0.5))
            .when(!running, |button| {
                button.on_click(cx.listener(move |this, _, window, cx| {
                    this.choose_action(action, window, cx);
                }))
            });
        let result = self
            .jobs
            .latest(action)
            .filter(|_| !running)
            .map(|job| {
                let color = if job.is_done() { good_color() } else { alert_color() };
                div()
                    .text_size(font_size(12.5))
                    .text_color(rgb(color))
                    .child(self.job_text(job))
            });
        list_row(first)
            .child(action_icon(action).size(px(20.)).text_color(rgb(highlight_color())))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(title(14.5, self.text(&format!("tool.{name}.title"))))
                    .child(muted(12.5).child(self.text(&format!("tool.{name}.description"))))
                    .children(result),
            )
            .children(self.undo_button(action, cx))
            .child(run)
    }

    pub fn undo_button(&self, action: Action, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let available = self.jobs.can_undo(action) && !self.jobs.is_running(action);
        available.then(|| {
            button("undo", ButtonKind::Plain, None, self.text("tools.undo"))
                .on_click(cx.listener(move |this, _, _, cx| this.run_action(action, true, cx)))
        })
    }

    pub fn job_text(&self, job: &Job) -> SharedString {
        match job.state {
            JobState::Running => self.text("tools.running"),
            JobState::Failed => self.text("tools.failed"),
            JobState::Finished(_) if job.undo => self.text("tools.undone"),
            JobState::Finished(Outcome::Done) => {
                self.text(&format!("tool.{}.done", job.action.name()))
            }
            JobState::Finished(Outcome::NothingToDo) if job.action.is_repair() => {
                self.text("tools.already_solved")
            }
            JobState::Finished(Outcome::NothingToDo) => self.text("tools.nothing_to_do"),
            JobState::Finished(Outcome::NotInstalled) => self.text("tools.not_installed"),
            JobState::Finished(Outcome::NotSolved) => self.text("tools.not_solved"),
            JobState::Finished(Outcome::Declined) => self.text("tools.declined"),
        }
    }
}
