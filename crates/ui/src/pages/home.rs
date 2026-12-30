use crate::language::format_time;
use crate::main_window::MainWindow;
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use yncorkit_scan::{Finding, Status};

const MAX_WARNINGS: usize = 5;
const HOME_PRIORITY_LIMIT: u8 = 8;

impl MainWindow {
    pub fn home(&self, area: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        let tools = self.shortcuts(cx);
        let is_searching = !self.search_text(cx).is_empty();
        let area = area.child(self.summary(cx)).child(self.warnings_header(cx));
        if self.shows_all_warnings || is_searching {
            return self.all_warnings(area, cx).children(tools);
        }
        let warnings = self.highlights();
        area.when(!warnings.is_empty(), |area| area.child(self.warning_list(&warnings, cx)))
            .children(tools)
    }

    fn highlights(&self) -> Vec<Finding> {
        let unrecognized = self
            .scan
            .with_status(Status::Unknown)
            .filter(|finding| finding.priority <= HOME_PRIORITY_LIMIT);
        self.scan
            .problems()
            .chain(unrecognized)
            .take(MAX_WARNINGS)
            .cloned()
            .collect()
    }

    fn warnings_header(&self, cx: &mut Context<Self>) -> Div {
        let more = if self.shows_all_warnings { "home.see_less" } else { "home.see_all" };
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_between()
            .child(title(17., self.text("home.warnings")))
            .child(self.period_picker(cx))
            .child(
                link("see_all", self.text(more)).on_click(cx.listener(|this, _, _, cx| {
                    this.shows_all_warnings = !this.shows_all_warnings;
                    cx.notify();
                })),
            )
    }

    pub fn summary(&self, cx: &mut Context<Self>) -> Div {
        panel()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_between()
            .gap_4()
            .px(px(22.))
            .py(px(18.))
            .child(
                div()
                    .min_w_0()
                    .child(title(25., self.summary_title()))
                    .child(muted(13.).child(self.summary_description())),
            )
            .child(self.scan_button(cx))
    }

    pub fn summary_title(&self) -> SharedString {
        match self.scan.problems().count() {
            0 if self.scan.is_running() => self.text("home.scanning"),
            0 => self.text("home.no_problems"),
            count => self.counted_text("home.problems_found", count),
        }
    }

    fn summary_description(&self) -> SharedString {
        let Some(finished_at) = self.scan.finished_at else {
            return self.text("home.reading");
        };
        let time = format_time(&self.translation, finished_at);
        let mut text = self.text("home.last_scan").replace("{time}", &time);
        let period = self.text(&format!("period.{}", self.settings.period.name()));
        text = text.replace("{period}", &period);
        if !self.scan.failed.is_empty() {
            let names: Vec<_> = self
                .scan
                .failed
                .iter()
                .map(|check| self.text(&format!("check.{}", check.name())).to_string())
                .collect();
            text.push_str(" • ");
            text.push_str(
                &self
                    .text("home.check_failed")
                    .replace("{names}", &names.join(", ")),
            );
        }
        text.into()
    }

    fn scan_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let icon = Some(icon!("scan"));
        button("scan", ButtonKind::Accent, icon, self.text("home.scan"))
            .h(px(38.))
            .px(px(16.))
            .text_size(font_size(14.5))
            .shadow(vec![BoxShadow {
                color: faded(accent_color(), 0x66).into(),
                offset: point(px(0.), px(0.)),
                blur_radius: px(18.),
                spread_radius: px(0.),
                inset: false,
            }])
            .on_click(cx.listener(|this, _, _, cx| this.start_scan(cx)))
    }
}
