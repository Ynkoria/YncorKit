use crate::language::format_time;
use crate::main_window::{Cleaning, Job, MainWindow};
use crate::style::*;
use gpui::*;
use std::time::SystemTime;

struct Row {
    time: SystemTime,
    name: SharedString,
    lines: Vec<SharedString>,
    undo: Option<Stateful<Div>>,
}

impl MainWindow {
    pub fn history(&self, cx: &mut Context<Self>) -> Div {
        let jobs = self.jobs.list.iter().map(|job| self.job_row(job, cx));
        let mut rows: Vec<_> = jobs.collect();
        rows.extend(self.cleanings.iter().map(|cleaning| self.cleaning_summary(cleaning)));
        if rows.is_empty() {
            return muted(13.).child(self.text("history.empty"));
        }
        rows.sort_by_key(|row| std::cmp::Reverse(row.time));
        let rows = rows.into_iter().enumerate().map(|(index, row)| {
            list_row(index == 0)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(title(14.5, row.name))
                        .children(row.lines.into_iter().map(|line| muted(12.5).child(line))),
                )
                .child(muted(12.5).child(format_time(&self.translation, row.time)))
                .children(row.undo)
        });
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(14.))
            .child(muted(12.5).child(self.text("history.not_saved")))
            .child(panel().children(rows))
    }

    fn job_row(&self, job: &Job, cx: &mut Context<Self>) -> Row {
        let latest = self.jobs.latest(job.action);
        let latest = latest.is_some_and(|latest| std::ptr::eq(latest, job));
        Row {
            time: job.time,
            name: self.text(&format!("tool.{}.title", job.action.name())),
            lines: vec![self.job_text(job)],
            undo: latest.then(|| self.undo_button(job.action, cx)).flatten(),
        }
    }

    fn cleaning_summary(&self, cleaning: &Cleaning) -> Row {
        Row {
            time: cleaning.time,
            name: self.plugin_text(&cleaning.plugin, "title"),
            lines: self.report_lines(&cleaning.report),
            undo: None,
        }
    }
}
