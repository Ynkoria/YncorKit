use crate::main_window::{KeyChoice, MainWindow};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::settings::fields;

impl MainWindow {
    pub fn key_section(&self, cx: &mut Context<Self>) -> Div {
        let is_used = self.settings.tools.video.shortcut;
        let taken = self.filming.taken.map(|key| {
            let text = self.text("video.key_taken").replace("{shortcut}", &key.text());
            div().text_size(font_size(12.)).text_color(rgb(caution_color())).child(text)
        });
        let keys = is_used.then(|| {
            fields()
                .child(self.key_field("video.record_key", KeyChoice::Record, cx))
                .child(self.key_field("video.pause_key", KeyChoice::Pause, cx))
        });
        let replay = self.key_field("replay.key", KeyChoice::Replay, cx);
        self.video_section(icon!("keyboard"), "video.keys")
            .child(self.key_switch(is_used, cx))
            .children(keys)
            .child(replay)
            .children(taken)
    }

    fn key_switch(&self, is_used: bool, cx: &mut Context<Self>) -> Div {
        let text = self.text("video.key");
        let switch = switch("video_key", is_used, text.clone()).on_click(cx.listener(
            |this, _, _, cx| {
                this.stop_recording(cx);
                this.change_tools(|tools| tools.video.shortcut ^= true, cx);
                this.update_video_keys(cx);
            },
        ));
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(10.))
            .text_size(font_size(13.))
            .child(div().min_w_0().child(text))
            .child(switch)
    }

    pub fn key_field(&self, name: &'static str, choice: KeyChoice, cx: &mut Context<Self>) -> Div {
        let is_choosing = self.filming.choosing == Some(choice);
        let options = &self.settings.tools.video;
        let text = match choice {
            _ if is_choosing => self.text("wheel.press_keys"),
            KeyChoice::Record => options.key().text().into(),
            KeyChoice::Pause => options.pause_key().text().into(),
            KeyChoice::Replay => options.replay_key().text().into(),
        };
        let button = button(name, ButtonKind::Plain, Some(icon!("keyboard")), text)
            .when(is_choosing, |button| {
                button
                    .border_color(rgb(highlight_color()))
                    .track_focus(&self.wheel.recorder)
                    .on_key_down(cx.listener(|this, event, _, cx| this.record_key(event, cx)))
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                this.toggle_video_key_choice(choice, window, cx);
            }));
        self.video_field(name, div().flex().child(button))
    }
}
