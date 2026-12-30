use crate::settings;
use crate::sounds::{Cue, play};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::MainWindow;
use yncorkit_platform::journal;

pub struct Notice {
    pub text: SharedString,
    pub is_problem: bool,
}

pub fn write_settings(_: &(), content: &String) -> bool {
    settings::write(content)
        .inspect_err(|error| journal::note(format_args!("Could not save the settings: {error}")))
        .is_ok()
}

impl MainWindow {
    pub fn save_settings(&mut self, cx: &mut Context<Self>) {
        let content = self.settings.written().filter(|_| self.can_save);
        let Some(content) = content else {
            return self.show_problem("problem.settings_not_saved", cx);
        };
        self.saving.put((), content);
        let saving = self.saving.clone();
        let job = cx.background_spawn(async move { saving.run(write_settings) });
        cx.spawn(async move |this, cx| {
            if job.await == Some(false) {
                let _ = this.update(cx, |this, cx| {
                    this.show_problem("problem.settings_not_saved", cx);
                });
            }
        })
        .detach();
    }

    pub fn show_message(&mut self, name: &str, cx: &mut Context<Self>) {
        self.notice = Some(Notice { text: self.text(name), is_problem: false });
        cx.notify();
    }

    pub fn show_problem(&mut self, name: &'static str, cx: &mut Context<Self>) {
        self.notice = Some(Notice { text: self.text(name), is_problem: true });
        play(Cue::Problem);
        cx.notify();
    }

    pub fn notice_bar(&self, cx: &mut Context<Self>) -> Option<Arriving<Div>> {
        let Notice { text, is_problem } = self.notice.as_ref()?;
        let (icon, color) = if *is_problem {
            (icon!("alert"), caution_color())
        } else {
            (icon!("check"), good_color())
        };
        let close = button("close_notice", ButtonKind::Plain, None, self.text("button.done"))
            .on_click(cx.listener(|this, _, _, cx| {
                this.notice = None;
                cx.notify();
            }));
        let bar = div()
                .flex()
                .flex_shrink_0()
                .items_center()
                .gap(px(12.))
                .px(px(23.))
                .py(px(10.))
                .border_t_1()
                .border_color(line_color())
                .bg(rgb(surface_color()))
                .text_size(font_size(13.))
                .child(icon.size(px(17.)).text_color(rgb(color)))
                .child(div().flex_1().min_w_0().child(text.clone()))
                .child(close);
        Some(arrive(text.clone(), [0., 10.], bar))
    }
}
