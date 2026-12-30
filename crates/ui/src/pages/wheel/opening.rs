use crate::main_window::MainWindow;
use crate::style::*;
use crate::wheel::Opening;
use gpui::prelude::*;
use gpui::*;
use std::time::Instant;

impl MainWindow {
    pub fn wheel_speeds(&self, cx: &mut Context<Self>) -> Div {
        let used = self.wheel.draft.motion.unwrap_or(self.theme.draft.motion);
        self.motion_speeds("wheel_motion", used, cx, |this, motion, cx| {
            this.change_wheel(|draft| draft.motion = Some(motion), cx);
            this.play_opening(cx);
        })
    }

    pub fn play_opening(&mut self, cx: &mut Context<Self>) {
        self.wheel.played_at = Some(Instant::now());
        cx.notify();
    }

    pub fn opening_picker(&self, cx: &mut Context<Self>) -> Div {
        let used = self.wheel.draft.opening;
        let name = |opening: Opening| self.text(&format!("wheel.opening.{}", opening.name()));
        let is_open = self.wheel.shows_openings;
        let list = is_open.then(|| {
            let rows = Opening::ALL.map(|opening| {
                div()
                    .id(opening.name())
                    .role(Role::Button)
                    .aria_label(name(opening))
                    .tab_index(0)
                    .px(px(10.))
                    .py(px(5.))
                    .rounded(corner_size(5.))
                    .text_size(font_size(13.))
                    .whitespace_nowrap()
                    .cursor_pointer()
                    .hover(|style| style.bg(shade(0x1c)))
                    .focus_visible(|style| style.bg(shade(0x1c)))
                    .when(opening == used, |row| row.text_color(rgb(highlight_color())))
                    .child(name(opening))
                    .on_click(cx.listener(move |this, _, _, cx| this.choose_opening(opening, cx)))
            });
            let list = drop_card("openings")
                .bottom(px(24.))
                .right_0()
                .min_w(px(170.))
                .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                    this.wheel.shows_openings = false;
                    cx.notify();
                }))
                .children(rows);
            deferred(arrive("list", RISE, list)).with_priority(1)
        });
        let picker = div()
            .id("opening")
            .role(Role::Button)
            .aria_label(name(used))
            .tab_index(0)
            .flex()
            .min_w_0()
            .items_center()
            .gap(px(5.))
            .px(px(4.))
            .rounded(corner_size(5.))
            .text_size(font_size(12.8))
            .cursor_pointer()
            .hover(|style| style.bg(shade(0x18)))
            .focus_visible(|style| style.bg(shade(0x24)))
            .child(div().min_w_0().truncate().child(name(used)))
            .child(icon!("down").flex_shrink_0().size(px(9.)).text_color(rgb(muted_color())))
            .when(!is_open, |picker| {
                picker.on_click(cx.listener(|this, _, _, cx| {
                    this.wheel.shows_openings = true;
                    cx.notify();
                }))
            });
        div().relative().flex().min_w_0().child(picker).children(list)
    }

    fn choose_opening(&mut self, opening: Opening, cx: &mut Context<Self>) {
        self.wheel.shows_openings = false;
        let is_off = self.wheel.draft.motion.unwrap_or(self.theme.draft.motion) == Motion::Off;
        self.change_wheel(
            |draft| {
                draft.opening = opening;
                if is_off {
                    draft.motion = Some(Motion::Smooth);
                }
            },
            cx,
        );
        self.play_opening(cx);
    }
}
