use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::{ColorPanel, STRIP};

const DOTS: usize = 4;

impl ColorPanel {
    pub fn strip(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let dots = self.recent.iter().skip(1).take(DOTS).map(|color| {
            div()
                .size(px(16.))
                .rounded_full()
                .border_1()
                .border_color(rgba(0x00000066))
                .bg(rgb(color.number()))
        });
        let name = div()
            .px(px(11.))
            .py(px(3.))
            .rounded_full()
            .bg(faded(surface_color(), 0xd0))
            .text_size(font_size(14.))
            .font_weight(FontWeight::MEDIUM)
            .child(self.color.hex());
        let close = div()
            .id("close_colors")
            .role(Role::Button)
            .aria_label(self.text("colors.close", cx))
            .p(px(8.))
            .rounded_full()
            .bg(faded(surface_color(), 0xd0))
            .hover(|style| style.bg(rgb(accent_fill())))
            .child(icon!("close").size(px(10.)).text_color(rgb(text_color())))
            .on_click(|_, window, cx| {
                cx.stop_propagation();
                window.remove_window();
            });
        let hint = if self.is_open { "colors.collapse" } else { "colors.expand" };
        div()
            .id("strip")
            .role(Role::Button)
            .aria_label(self.text(hint, cx))
            .tab_index(0)
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(7.))
            .when(self.is_open, |strip| strip.h(px(STRIP.1)).rounded_tl(corner_size(11.)))
            .when(!self.is_open, |strip| strip.flex_1().rounded_l(corner_size(10.)))
            .px(px(11.))
            .bg(rgb(self.color.number()))
            .cursor_pointer()
            .child(name)
            .child(div().flex_1())
            .children(dots)
            .child(close)
            .on_click(cx.listener(|this, _, window, cx| this.set_open(!this.is_open, window, cx)))
    }
}
