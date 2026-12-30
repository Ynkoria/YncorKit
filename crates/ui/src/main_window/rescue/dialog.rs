use super::{Dialog, MainWindow, Rescue};
use crate::language::format_time;
use crate::safety::backup::Kind;
use crate::safety::{Crash, REPORT_PAGE, part_of, report};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;

type Parts = (SharedString, Div, Div);

impl MainWindow {
    pub fn rescue_dialog(&self, rescue: &Rescue, cx: &mut Context<Self>) -> Parts {
        let (heading, lines) = match rescue {
            Rescue::Crash(crash) => ("crash.title", self.crash_lines(crash)),
            Rescue::Damaged => ("crash.damaged_title", vec![self.text("problem.damaged_settings")]),
            Rescue::Asked => ("safe.title", vec![self.text("safe.text")]),
        };
        let crash = match rescue {
            Rescue::Crash(crash) => Some(crash),
            _ => None,
        };
        let steady = self.backups.known.iter().find(|backup| backup.kind == Kind::Steady).cloned();
        let steady = steady.filter(|_| *rescue != Rescue::Asked).map(|steady| {
            let time = format_time(&self.translation, steady.time());
            let text = self.text("crash.use_backup").replace("{time}", &time);
            button("use_backup", ButtonKind::Plain, Some(icon!("restore")), text.into())
                .on_click(cx.listener(move |this, _, _, cx| this.return_to(&steady, true, cx)))
        });
        let list = self.waiting_list(cx);
        let has_list = list.is_some();
        let body = column()
            .children(lines.into_iter().map(|line| div().child(line)))
            .children(list)
            .child(muted(12.5).child(self.text("crash.kept")))
            .children(steady.map(|button| div().flex().child(button)))
            .children(crash.map(|crash| div().flex().child(self.report_button(crash, cx))));
        let open = has_list.then(|| {
            button("open_chosen", ButtonKind::Primary, None, self.text("safe.open_chosen"))
                .on_click(cx.listener(|this, _, window, cx| this.finish_rescue(true, window, cx)))
        });
        let (kind, name) = if has_list {
            (ButtonKind::Plain, "safe.keep_closed")
        } else {
            (ButtonKind::Primary, "button.done")
        };
        let done = button("rescue_done", kind, None, self.text(name))
            .on_click(cx.listener(|this, _, window, cx| this.finish_rescue(false, window, cx)));
        (self.text(heading), body, div().flex().gap_2().child(done).children(open))
    }

    fn report_button(&self, crash: &Crash, cx: &mut Context<Self>) -> Stateful<Div> {
        let crash = crash.clone();
        button("show_report", ButtonKind::Plain, Some(icon!("document")), self.text("report.show"))
            .on_click(cx.listener(move |this, _, window, cx| {
                let crash = crash.clone();
                this.open_dialog(Dialog::Report { crash, returns: true }, window, cx);
            }))
    }

    pub fn report_dialog(&self, crash: &Crash, returns: bool, cx: &mut Context<Self>) -> Parts {
        let body = column()
            .children(self.crash_lines(crash).into_iter().map(|line| div().child(line)))
            .child(self.report_box(crash, cx));
        let done = button("report_done", ButtonKind::Primary, None, self.text("button.done"))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.close_dialog(cx);
                if returns {
                    this.open_rescue(window, cx);
                }
            }));
        (self.text("report.heading"), body, div().child(done))
    }

    fn crash_lines(&self, crash: &Crash) -> Vec<SharedString> {
        let time = format_time(&self.translation, crash.time());
        let name = if crash.is_bar { "crash.bar_happened" } else { "crash.happened" };
        let part = self.text(part_of(&crash.place));
        vec![
            self.text(name).replace("{time}", &time).into(),
            self.text(crash.reason()),
            self.text("crash.place").replace("{part}", &part).into(),
        ]
    }

    fn waiting_list(&self, cx: &mut Context<Self>) -> Option<Div> {
        let waiting = self.settings.waiting();
        if waiting.is_empty() {
            return None;
        }
        let rows = waiting.into_iter().map(|risky| {
            let is_chosen = self.safety.chosen.contains(&risky);
            checkbox(risky.name(), is_chosen, self.text(risky.text()))
                .on_click(cx.listener(move |this, _, _, cx| this.choose_risky(risky, cx)))
        });
        let list = framed().gap(px(8.)).child(title(13., self.text("crash.paused")));
        Some(list.children(rows))
    }

    fn report_box(&self, crash: &Crash, cx: &mut Context<Self>) -> Div {
        let text = report(crash, self.translation.selected);
        let lines = text.lines().map(|line| div().child(SharedString::from(line.to_owned())));
        let shown = framed().gap(px(3.)).text_size(font_size(12.)).children(lines);
        let name = if self.safety.is_copied { "report.copied" } else { "report.copy" };
        let copied = text.clone();
        let copy = button("copy_report", ButtonKind::Plain, Some(icon!("clipboard")), self.text(name))
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(copied.clone()));
                cx.open_url(REPORT_PAGE);
                this.safety.is_copied = true;
                cx.notify();
            }));
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(title(13., self.text("report.ask")))
            .child(muted(12.5).child(self.text("report.how")))
            .child(shown)
            .child(div().flex().child(copy))
    }

    pub fn safe_bar(&self, cx: &mut Context<Self>) -> Option<Div> {
        if !self.is_safe() {
            return None;
        }
        let text = self.counted_text("safe.bar", self.settings.waiting().len());
        let open = button("open_rescue", ButtonKind::Plain, None, self.text("safe.open"))
            .on_click(cx.listener(|this, _, window, cx| this.open_rescue(window, cx)));
        let bar = div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(12.))
            .px(px(23.))
            .py(px(8.))
            .border_b_1()
            .border_color(line_color())
            .text_size(font_size(13.))
            .child(icon!("alert").size(px(17.)).text_color(rgb(caution_color())))
            .child(div().flex_1().min_w_0().child(text))
            .child(open);
        Some(bar)
    }
}

fn column() -> Div {
    div().flex().flex_col().gap(px(12.)).text_size(font_size(13.5))
}

fn framed() -> Div {
    div()
        .flex()
        .flex_col()
        .p(px(12.))
        .rounded(corner_size(10.))
        .border_1()
        .border_color(line_color())
        .bg(shade(0x08))
}
