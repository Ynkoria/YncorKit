use crate::language::Translation;
use crate::main_window::MainWindow;
use crate::sounds::{Cue, SoundSettings, play};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::notes::open_path;
use yncorkit_platform::journal;

const VOLUME_STEP: usize = 10;
const VOLUME_STEPS: usize = 10;

impl MainWindow {
    pub fn settings(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let sounds = self.settings.sounds;
        let volume = sounds
            .enabled
            .then(|| self.setting("sound_volume", false, self.volume_control(sounds.volume, cx)));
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
        let sounds_button = button("sounds", ButtonKind::Plain, None, on_or_off(sounds.enabled))
            .when(sounds.enabled, |button| button.border_color(rgb(accent_color())))
            .on_click(cx.listener(|this, _, _, cx| {
                this.change_sounds(|sounds| sounds.enabled = !sounds.enabled, cx);
            }));
        let developer = self.settings.developer;
        let developer_button =
            button("developer", ButtonKind::Plain, None, on_or_off(developer))
                .when(developer, |button| button.border_color(rgb(accent_color())))
                .on_click(cx.listener(|this, _, _, cx| this.toggle_developer(cx)));
        let log_button = button("problem_log", ButtonKind::Plain, None, self.text("tools.open"))
            .on_click(cx.listener(|this, _, _, cx| match journal::file() {
                Some(file) => open_path(file, cx),
                None => this.show_message("settings.problem_log_empty", cx),
            }));
        let report_button = button("last_report", ButtonKind::Plain, None, self.text("tools.open"))
            .on_click(cx.listener(|this, _, window, cx| this.open_last_report(window, cx)));
        let safe_button = (!self.is_safe()).then(|| {
            button("safe_mode", ButtonKind::Plain, None, self.text("safe.reopen"))
                .on_click(cx.listener(|this, _, _, cx| this.reopen_safely(cx)))
        });
        let backup_name = if self.backups.is_open { "taskbar.less" } else { "tools.open" };
        let backup_button = button("backups", ButtonKind::Plain, None, self.text(backup_name))
            .on_click(cx.listener(|this, _, _, cx| this.toggle_backups(cx)));
        panel()
            .flex_shrink_0()
            .child(self.setting("language", true, language_list().children(languages)))
            .child(self.setting("streaming", false, div().child(streaming_button)))
            .child(self.setting("wheel", false, div().child(wheel_button)))
            .child(self.setting("tray", false, div().child(tray_button)))
            .child(self.setting("sounds", false, div().child(sounds_button)))
            .children(volume)
            .child(self.setting("developer", false, div().child(developer_button)))
            .child(self.setting("problem_log", false, div().child(log_button)))
            .child(self.setting("last_report", false, div().child(report_button)))
            .child(self.setting("backup", false, div().child(backup_button)))
            .children(self.backup_list(cx))
            .children(safe_button.map(|button| self.setting("safe_mode", false, div().child(button))))
    }

    fn volume_control(&self, volume: u32, cx: &mut Context<Self>) -> Div {
        let main = cx.entity();
        let set = move |step: &usize, _: &mut Window, cx: &mut App| {
            let volume = ((step + 1) * VOLUME_STEP) as u32;
            main.update(cx, |this, cx| this.change_sounds(|sounds| sounds.volume = volume, cx));
        };
        let step = (volume as usize / VOLUME_STEP).clamp(1, VOLUME_STEPS) - 1;
        let name = self.text("settings.sound_volume");
        let bar = slider("sound_volume", name, VOLUME_STEPS, step, highlight_color(), set);
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap_3()
            .child(bar.w(px(200.)))
            .child(muted(12.5).w(px(40.)).text_right().child(self.counted_text("system.percent", volume as usize)))
    }

    fn change_sounds(
        &mut self,
        change: impl FnOnce(&mut SoundSettings),
        cx: &mut Context<Self>,
    ) {
        change(&mut self.settings.sounds);
        self.settings.sounds.apply();
        play(Cue::Choose);
        self.save_settings(cx);
        cx.notify();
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
