use crate::language::Translation;
use crate::main_window::MainWindow;
use crate::style::*;
use gpui::prelude::*;
use gpui::*;

impl MainWindow {
    pub fn settings(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let languages = Translation::languages().into_iter().map(|(code, name)| {
            let selected = self.translation.selected == code;
            button(code, ButtonKind::Plain, None, name)
                .when(selected, |button| button.border_color(rgb(accent_color())))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.choose_language(code, cx);
                }))
        });
        let streaming = self.streaming();
        let streaming_text = self.text(if streaming { "settings.on" } else { "settings.off" });
        let streaming_button = button("streaming_mode", ButtonKind::Plain, None, streaming_text)
            .when(streaming, |button| button.border_color(rgb(accent_color())))
            .on_click(cx.listener(|this, _, _, cx| this.toggle_streaming(cx)));
        let on_or_off = |on| self.text(if on { "settings.on" } else { "settings.off" });
        let (enabled, tray) = (self.settings.wheel.enabled, self.settings.wheel.tray);
        let wheel_button = button("wheel", ButtonKind::Plain, None, on_or_off(enabled))
            .when(enabled, |button| button.border_color(rgb(accent_color())))
            .on_click(cx.listener(|this, _, _, cx| {
                this.switch_wheel(|wheel| wheel.enabled = !wheel.enabled, cx);
            }));
        let tray_button =
            button("tray", ButtonKind::Plain, None, on_or_off(tray))
                .when(tray, |button| button.border_color(rgb(accent_color())))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.switch_wheel(|wheel| wheel.tray = !wheel.tray, cx);
                }));
        panel()
            .flex_shrink_0()
            .child(self.setting("language", true, language_list().children(languages)))
            .child(self.setting("streaming", false, div().child(streaming_button)))
            .child(self.setting("wheel", false, div().child(wheel_button)))
            .child(self.setting("tray", false, div().child(tray_button)))
    }

    fn setting(&self, name: &str, first: bool, control: Div) -> Div {
        list_row(first)
            .justify_between()
            .child(
                div()
                    .min_w_0()
                    .child(title(14.5, self.text(&format!("settings.{name}"))))
                    .child(muted(12.5).child(self.text(&format!("settings.{name}_description")))),
            )
            .child(control)
    }
}

fn language_list() -> Div {
    div().flex().flex_wrap().justify_end().gap_2().max_w(px(560.)).flex_shrink_0()
}
