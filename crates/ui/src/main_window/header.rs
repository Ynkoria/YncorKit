use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::scene::HEADER_HEIGHT;
use super::{MainWindow, Page};

impl MainWindow {
    pub fn header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let (middle, buttons) = if matches!(self.page, Page::Wheel | Page::Theme) {
            (div().child(self.shortcut_button(cx)), self.wheel_buttons(cx))
        } else {
            let buttons = div()
                .children(self.warning_badge())
                .child(self.streaming_button(cx));
            (div().w(px(340.)).child(self.search.clone()), buttons)
        };
        let light = light_line(320.).absolute().top(px(-2.)).left(relative(0.5)).ml(px(-160.));
        let spark = light_line(110.)
            .absolute()
            .top(px(-2.))
            .left(relative(0.5))
            .ml(px(-55.))
            .rounded_full()
            .shadow(glow(glow_color(), 0x68, 14.));
        div()
            .relative()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_between()
            .h(px(HEADER_HEIGHT))
            .pl(px(28.))
            .pr(px(28.))
            .border_t_1()
            .border_b_1()
            .border_color(rgb(tone(0x48474c)))
            .bg(header_color())
            .child(
                div()
                    .flex()
                    .items_center()
                    .min_w_0()
                    .max_w(relative(0.32))
                    .child(div().ml(px(-2.)).child(logo(34.)))
                    .child(
                        title(22., self.text("app.brand"))
                            .ml(px(7.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(tinted(0xdcaea3))),
                    )
                    .child(self.window_name()),
            )
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(middle),
            )
            .child(buttons.flex().items_center().gap(px(14.)))
            .child(light)
            .child(spark)
    }

    fn window_name(&self) -> Div {
        div()
            .flex()
            .min_w_0()
            .items_center()
            .ml(px(14.))
            .gap(px(14.))
            .child(div().w(px(1.)).h(px(22.)).bg(rgb(tone(0x5b5a5f))))
            .child(
                div()
                    .text_size(font_size(17.))
                    .min_w_0()
                    .truncate()
                    .text_color(rgb(tinted(0xdac3c0)))
                    .child(self.text("app.window_name")),
            )
    }

    fn shortcut_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let draft = &self.wheel.draft;
        let text = if self.wheel.recording {
            self.text("wheel.press_keys")
        } else {
            self.text("wheel.shortcut")
                .replace("{mouse}", &draft.mouse)
                .replace("{keyboard}", &draft.keyboard)
                .into()
        };
        button("shortcut", ButtonKind::Plain, Some(icon!("keyboard")), text)
            .text_size(font_size(13.))
            .bg(rgb(tone(0x4b4246)))
            .border_color(rgb(if self.wheel.recording { highlight_color() } else { tone(0x6a5f63) }))
            .child(icon!("sliders").ml(px(2.)).size(px(16.)).text_color(rgb(text_color())))
            .track_focus(&self.wheel.recorder)
            .on_key_down(cx.listener(|this, event, _, cx| this.record_key(event, cx)))
            .on_click(cx.listener(|this, _, window, cx| this.toggle_recording(window, cx)))
    }

    fn wheel_buttons(&self, cx: &mut Context<Self>) -> Div {
        let text = self.text(if self.wheel.just_saved { "wheel.saved" } else { "wheel.save" });
        let save = button("save", ButtonKind::Primary, None, text)
            .on_click(cx.listener(|this, _, _, cx| match this.page {
                Page::Theme => this.save_theme(cx),
                _ => this.save_wheel(cx),
            }));
        let reset = button("reset", ButtonKind::Plain, None, self.text("wheel.reset"))
            .on_click(cx.listener(|this, _, _, cx| match this.page {
                Page::Theme => this.reset_theme(cx),
                _ => this.reset_wheel(cx),
            }));
        div().child(save).child(reset)
    }

    fn streaming_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let (kind, name) = if self.streaming() {
            (ButtonKind::Accent, "privacy.streaming_on")
        } else {
            (ButtonKind::Plain, "privacy.streaming")
        };
        button("streaming", kind, Some(icon!("eye-off")), self.text(name))
            .on_click(cx.listener(|this, _, _, cx| this.toggle_streaming(cx)))
    }

    fn warning_badge(&self) -> Option<Div> {
        let count = self.scan.problems().count();
        (count > 0).then(|| {
            badge(
                caution_color(),
                Some(icon!("warning")),
                self.counted_text("header.warnings_found", count),
            )
        })
    }
}
