mod category;
mod files;
mod footer;
mod report;

use crate::main_window::{Cleanup, MainWindow};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use yncorkit_plugins::cleanup::{Amount, Group};

const COLUMNS: [[Group; 2]; 2] = [
    [Group::Safe, Group::Caution],
    [Group::Suggestion, Group::Large],
];

fn group_style(group: Group) -> (&'static str, Svg, u32) {
    match group {
        Group::Safe => ("safe", icon!("clean"), accent_color()),
        Group::Suggestion => ("suggestion", icon!("info"), caution_color()),
        Group::Caution => ("caution", icon!("warning"), alert_color()),
        Group::Large => ("large", icon!("box"), accent_color()),
    }
}

impl MainWindow {
    pub fn cleanup_page(&self, area: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        let Some(cleanup) = &self.cleanup else {
            return area;
        };
        let busy = cleanup.cleaning.is_some();
        let columns = COLUMNS.map(|groups| {
            div()
                .flex()
                .flex_col()
                .flex_1()
                .flex_basis(px(0.))
                .min_w_0()
                .gap(px(14.))
                .children(
                    groups
                        .into_iter()
                        .filter_map(|group| self.cleanup_group(cleanup, group, cx)),
                )
        });
        area.child(self.cleanup_heading(cleanup, cx))
            .children(cleanup.report.as_ref().map(|report| self.cleanup_result(report)))
            .child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .items_start()
                    .gap(px(14.))
                    .when(busy, |columns| columns.opacity(0.5))
                    .children(columns),
            )
    }

    fn cleanup_heading(&self, cleanup: &Cleanup, cx: &mut Context<Self>) -> Div {
        let plugin = cleanup.plugin.clone();
        let ready = cleanup.cleaning.is_none() && !cleanup.is_scanning();
        let text = self.text(if cleanup.is_scanning() { "cleanup.scanning" } else { "home.scan" });
        let again = button("scan_disk", ButtonKind::Plain, None, text)
            .when(!ready, |button| button.opacity(0.5))
            .when(ready, |button| {
                button.on_click(cx.listener(move |this, _, _, cx| this.scan_disk(plugin.clone(), cx)))
            });
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_between()
            .gap_4()
            .child(
                div()
                    .min_w_0()
                    .child(title(22., self.plugin_text(&cleanup.plugin, "title")))
                    .child(muted(13.).child(self.plugin_text(&cleanup.plugin, "description"))),
            )
            .child(again)
    }

    fn cleanup_group(&self, cleanup: &Cleanup, group: Group, cx: &mut Context<Self>) -> Option<Div> {
        let (name, icon, color) = group_style(group);
        let mut amount = Amount::default();
        let mut rows = Vec::new();
        for (index, category, found) in cleanup.rows(group) {
            amount.add(found.amount.files, found.amount.bytes);
            rows.push(if group == Group::Large {
                self.large_files(index, found, cx)
            } else {
                self.category_row(cleanup, index, category, found, cx)
            });
        }
        let heading = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(14.))
            .py(px(10.))
            .child(icon.size(px(20.)).flex_shrink_0().text_color(rgb(color)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(title(14.5, self.text(&format!("cleanup.{name}.title"))))
                    .child(muted(12.).child(self.text(&format!("cleanup.{name}.description")))),
            )
            .child(muted(12.5).flex_shrink_0().child(self.amount_text(amount)));
        (!rows.is_empty()).then(|| panel().child(heading).children(rows))
    }
}
