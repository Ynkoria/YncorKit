use super::cards::card_heading;
use crate::main_window::MainWindow;
use crate::style::*;
use crate::taskbar::Half;
use gpui::prelude::*;
use gpui::*;

impl MainWindow {
    pub fn bar_stage(&self, cx: &mut Context<Self>) -> Div {
        let body = div().relative().w_full();
        let body = match self.bar.half {
            None => body.child(self.bar.preview.clone()),
            Some(_) => body.child(self.bar.decor.clone()),
        };
        let side = || div().flex().flex_1().min_w_0();
        let heading = div()
            .flex()
            .items_center()
            .px(px(16.))
            .border_b_1()
            .border_color(line_color())
            .child(side().child(card_heading(icon!("eye"), self.text("taskbar.look.preview"))))
            .child(self.halves(cx))
            .child(side());
        panel().flex().flex_col().flex_shrink_0().overflow_hidden().child(heading).child(body)
    }

    fn halves(&self, cx: &mut Context<Self>) -> Div {
        let halves = [
            ("bar_half", "taskbar.tab.bar", None),
            ("corner_half", "taskbar.tab.corners", Some(Half::Corners)),
            ("frame_half", "taskbar.tab.frame", Some(Half::Frame)),
        ];
        let used = self.bar.half;
        let halves = halves.map(|(id, name, half)| {
            let (is_used, text) = (used == half, self.text(name));
            let line = is_used.then(|| {
                let line = div().rounded_full().bg(rgb(highlight_color())).shadow(glow(highlight_color(), 0x60, 6.));
                div().absolute().left_0().right_0().bottom(px(-1.)).h(px(2.)).child(glide("bar_halves", id, line))
            });
            div()
                .id(id)
                .role(Role::Tab)
                .aria_label(text.clone())
                .aria_selected(is_used)
                .tab_index(0)
                .relative()
                .flex()
                .items_center()
                .h(px(40.))
                .px(px(11.))
                .text_size(font_size(13.5))
                .text_color(rgb(if is_used { text_color() } else { muted_color() }))
                .when(is_used, |tab| tab.font_weight(FontWeight::MEDIUM))
                .cursor_pointer()
                .hover(|style| style.text_color(rgb(text_color())))
                .focus_visible(|style| style.bg(shade(0x18)))
                .child(text)
                .children(line)
                .on_click(cx.listener(move |this, _, _, cx| this.open_half(half, cx)))
        });
        div().flex().flex_shrink_0().gap(px(4.)).children(halves)
    }
}
