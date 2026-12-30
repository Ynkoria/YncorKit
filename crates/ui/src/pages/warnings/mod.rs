mod details;
mod period;
mod row;

pub use row::Appearance;

use crate::main_window::MainWindow;
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use yncorkit_scan::{Finding, Status};

impl MainWindow {
    pub fn all_warnings(&self, area: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        let problems = self.search_in(self.scan.problems(), cx);
        let unrecognized = self.search_in(self.scan.with_status(Status::Unknown), cx);
        let hidden = self.search_in(self.scan.with_status(Status::Hidden), cx);
        let past = self.search_in(self.scan.with_status(Status::Past), cx);
        let empty = problems.is_empty() && unrecognized.is_empty() && past.is_empty();
        area.when(empty, |area| area.child(self.no_results()))
            .when(!problems.is_empty(), |area| {
                area.child(self.warning_list(&problems, cx))
            })
            .when(!unrecognized.is_empty(), |area| {
                area.child(self.section_title("unrecognized"))
                    .child(self.warning_list(&unrecognized, cx))
            })
            .when(!past.is_empty(), |area| {
                area.child(self.section_title("past"))
                    .child(self.warning_list(&past, cx))
            })
            .when(!hidden.is_empty(), |area| {
                area.child(self.hidden_row(&hidden, cx))
                    .when(self.show_hidden, |area| {
                        area.child(self.warning_list(&hidden, cx))
                    })
            })
    }

    pub fn warning_list(&self, findings: &[Finding], cx: &mut Context<Self>) -> Div {
        panel().flex_shrink_0().children(
            findings
                .iter()
                .enumerate()
                .map(|(index, finding)| self.warning_row(finding, index, cx)),
        )
    }

    pub fn finding_matches_search(&self, finding: &Finding, cx: &App) -> bool {
        let texts = [
            self.finding_text(finding, |text| &text.title),
            self.finding_text(finding, |text| &text.description),
        ];
        self.matches_search(&texts, cx)
    }

    fn search_in<'a>(&self, findings: impl Iterator<Item = &'a Finding>, cx: &App) -> Vec<Finding> {
        findings
            .filter(|finding| self.finding_matches_search(finding, cx))
            .cloned()
            .collect()
    }

    fn section_title(&self, name: &str) -> Div {
        div()
            .flex_shrink_0()
            .pt(px(6.))
            .child(title(17., self.text(&format!("warnings.{name}"))))
            .child(muted(12.5).child(self.text(&format!("warnings.{name}_description"))))
    }

    fn hidden_row(&self, hidden: &[Finding], cx: &mut Context<Self>) -> Div {
        let count = hidden.iter().map(|finding| finding.count).sum();
        let name = if self.show_hidden {
            "warnings.hide"
        } else {
            "warnings.show"
        };
        muted(12.5)
            .flex()
            .flex_shrink_0()
            .gap(px(5.))
            .child(self.counted_text("warnings.hidden_summary", count))
            .child("•")
            .child(
                link("hidden", self.text(name)).on_click(cx.listener(|this, _, _, cx| {
                    this.show_hidden = !this.show_hidden;
                    cx.notify();
                })),
            )
    }
}
