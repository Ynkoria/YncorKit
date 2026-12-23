use crate::language::format_count;
use crate::main_window::MainWindow;
use crate::style::*;
use gpui::*;
use yncorkit_plugins::cleanup::Report;

impl MainWindow {
    pub fn cleanup_effects(&self) -> SharedString {
        let Some(cleanup) = &self.cleanup else {
            return SharedString::default();
        };
        let mut lines = Vec::new();
        if cleanup.total.deleted.files > 0 {
            lines.push(self.fill_amount("cleanup.will_delete", cleanup.total.deleted));
        }
        if cleanup.total.recycled.files > 0 {
            lines.push(self.fill_amount("cleanup.will_recycle", cleanup.total.recycled));
        }
        let personal = cleanup.plugin.cleanup.category.iter().zip(&cleanup.found);
        for (category, found) in personal {
            let place = category.place;
            if found.selected && found.amount.files > 0 && place.is_personal() && !place.goes_to_bin() {
                let text = |area| format!("category.{}.{area}", category.name);
                let name = self.plugin_text(&cleanup.plugin, &text("title"));
                let effect = self.plugin_text(&cleanup.plugin, &text("effect"));
                lines.push(format!("{name}: {effect}").into());
            }
        }
        lines.push(self.text("cleanup.in_use_note"));
        lines.join("\n").into()
    }

    pub fn cleanup_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        button("confirm_cleanup", ButtonKind::Accent, None, self.text("cleanup.confirm")).on_click(
            cx.listener(|this, _, _, cx| {
                this.close_dialog(cx);
                this.start_cleaning(cx);
            }),
        )
    }

    pub fn cleanup_result(&self, report: &Report) -> Div {
        panel()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(3.))
            .px(px(18.))
            .py(px(12.))
            .child(title(14.5, self.text("cleanup.finished")))
            .children(self.report_lines(report).into_iter().map(|line| muted(13.).child(line)))
    }

    pub fn report_lines(&self, report: &Report) -> Vec<SharedString> {
        let mut lines = Vec::new();
        if report.deleted.files > 0 {
            lines.push(self.fill_amount("cleanup.deleted", report.deleted));
        }
        if report.recycled.files > 0 {
            lines.push(self.fill_amount("cleanup.recycled", report.recycled));
        }
        if lines.is_empty() {
            lines.push(self.text("cleanup.nothing_deleted"));
        }
        let skipped = [
            ("cleanup.in_use", report.in_use),
            ("cleanup.no_room", report.no_room_in_bin),
            ("cleanup.left", report.left),
        ];
        for (name, count) in skipped {
            if count > 0 {
                let count = format_count(&self.translation, count);
                lines.push(self.text(name).replace("{count}", &count).into());
            }
        }
        if report.stopped {
            lines.push(self.text("cleanup.stopped"));
        }
        lines
    }
}
