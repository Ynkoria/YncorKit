use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::MainWindow;

pub struct Notice {
    pub text: SharedString,
    pub is_problem: bool,
}

impl MainWindow {
    pub fn save_settings(&mut self, cx: &mut Context<Self>) {
        if !self.can_save || self.settings.save().is_err() {
            self.show_problem("problem.settings_not_saved", cx);
        }
    }

    pub fn show_problem(&mut self, name: &'static str, cx: &mut Context<Self>) {
        self.notice = Some(Notice { text: self.text(name), is_problem: true });
        cx.notify();
    }

    pub fn notice_bar(&self, cx: &mut Context<Self>) -> Option<Div> {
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
        Some(
            div()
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
                .child(close),
        )
    }
}
