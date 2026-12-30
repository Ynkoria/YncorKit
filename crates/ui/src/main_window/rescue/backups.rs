use super::MainWindow;
use crate::language::format_time;
use crate::safety::backup::{self, Backup, Kind};
use crate::safety::guard;
use crate::style::*;
use gpui::prelude::*;
use gpui::*;

impl MainWindow {
    pub fn back_up(&self, kind: Kind, cx: &Context<Self>) {
        if let Some(content) = self.settings.written().filter(|_| self.can_save) {
            cx.background_spawn(async move { backup::keep(kind, &content) }).detach();
        }
    }

    pub fn toggle_backups(&mut self, cx: &mut Context<Self>) {
        self.backups.is_open = !self.backups.is_open;
        if self.backups.is_open {
            self.backups.known = backup::all();
        }
        cx.notify();
    }

    pub fn return_to(&mut self, backup: &Backup, is_careful: bool, cx: &mut Context<Self>) {
        if self.filming.is_working() {
            return self.show_problem("safe.busy", cx);
        }
        let Some(mut settings) = backup.settings() else {
            return self.show_problem("problem.backup_unreadable", cx);
        };
        self.back_up(Kind::Return, cx);
        if is_careful {
            settings.pause_risky(false);
        }
        self.settings = settings;
        self.can_save = true;
        self.save_settings(cx);
        self.close_dialog(cx);
        if guard::return_after_leaving(false) {
            cx.quit();
        } else {
            self.show_message("settings.backup_restart", cx);
        }
    }

    pub fn backup_list(&self, cx: &mut Context<Self>) -> Option<Div> {
        if !self.backups.is_open {
            return None;
        }
        let rows = self.backups.known.iter().enumerate().map(|(place, backup)| {
            let time = format_time(&self.translation, backup.time());
            let kind = self.text(&format!("settings.backup_{}", backup.kind.name()));
            let used = backup.clone();
            let back = button(("backup", place), ButtonKind::Plain, None, self.text("settings.backup_use"))
                .on_click(cx.listener(move |this, _, _, cx| this.return_to(&used, false, cx)));
            let texts = div().min_w_0().child(title(13.5, time.into())).child(muted(12.5).child(kind));
            div().flex().items_center().justify_between().gap(px(12.)).child(texts).child(back)
        });
        let rows: Vec<_> = rows.collect();
        let is_empty = rows.is_empty();
        let list = div().flex().flex_col().gap(px(10.)).px(px(18.)).pb(px(16.)).children(rows);
        Some(list.when(is_empty, |list| list.child(muted(13.).child(self.text("settings.backup_none")))))
    }
}
