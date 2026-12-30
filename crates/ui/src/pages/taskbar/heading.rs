use crate::main_window::MainWindow;
use crate::style::*;
use crate::taskbar::Half;
use crate::taskbar::settings::Fill;
use gpui::prelude::*;
use gpui::*;

type Toggle = fn(&mut MainWindow, bool, &mut Context<MainWindow>);

impl MainWindow {
    pub fn bar_heading(&self, cx: &mut Context<Self>) -> Div {
        let text = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(title(24., self.text("taskbar.look.heading")))
            .child(self.bar_state());
        let texts = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(px(4.))
            .child(text)
            .child(muted(13.).child(self.text("taskbar.look.details")));
        let buttons = self.bar_buttons(cx).flex().flex_shrink_0().items_center().gap(px(9.));
        div().flex().flex_shrink_0().items_center().gap(px(16.)).child(texts).child(buttons)
    }

    fn bar_state(&self) -> Div {
        let bar = &self.settings.taskbar;
        let is_on = match self.bar.half {
            None => bar.enabled,
            Some(Half::Corners) => bar.corners.enabled,
            Some(Half::Frame) => bar.frame.enabled,
        };
        let is_live = self.bar.half.is_some() || bar.style.color.fill == Fill::Ambience;
        let text = if !is_on {
            self.text("taskbar.is_closed")
        } else if is_live {
            format!("{} • {}", self.text("taskbar.look.active"), self.text("taskbar.look.live")).into()
        } else {
            self.text("taskbar.look.active")
        };
        let color = if is_on { highlight_color() } else { muted_color() };
        badge(color, None, text).h(px(22.)).px(px(8.)).rounded(corner_size(6.)).font_weight(FontWeight::MEDIUM)
    }

    fn bar_buttons(&self, cx: &mut Context<Self>) -> Div {
        let bar = &self.settings.taskbar;
        let (is_on, toggle): (bool, Toggle) = match self.bar.half {
            None => (bar.enabled, Self::toggle_taskbar),
            Some(Half::Corners) => (bar.corners.enabled, Self::toggle_corners),
            Some(Half::Frame) => (bar.frame.enabled, Self::toggle_frame),
        };
        let can_undo = self.bar.can_undo();
        let undo = button("undo_bar", ButtonKind::Plain, Some(icon!("undo")), self.text("taskbar.undo"))
            .when(!can_undo, |button| button.opacity(0.45).tab_stop(false))
            .when(can_undo, |button| button.on_click(cx.listener(|this, _, _, cx| this.undo_bar(cx))));
        let reset = button("reset_bar", ButtonKind::Plain, Some(icon!("refresh")), self.text("taskbar.look.reset"))
            .on_click(cx.listener(|this, _, _, cx| this.reset_bar(cx)));
        let name = if is_on { "taskbar.is_open" } else { "taskbar.is_closed" };
        let switch = switch("bar_switch", is_on, self.text("menu.taskbar"))
            .on_click(cx.listener(move |this, _, _, cx| toggle(this, !is_on, cx)));
        div().child(undo).child(reset).child(title(13.5, self.text(name)).ml(px(8.))).child(switch)
    }
}
