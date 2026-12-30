use crate::feature::Feature;
use crate::module::Module;
use crate::taskbar::IS_OFFERED;
use crate::wheel::watch_video_keys;
use gpui::*;
use super::{KeyChoice, MainWindow, Page, Topic};
use yncorkit_platform::shortcut::{Shortcut, Trigger};

impl MainWindow {
    pub fn has(&self, feature: Feature) -> bool {
        !self.settings.closed_features.contains(&feature)
    }

    pub fn is_offered(&self, page: Page) -> bool {
        match page {
            Page::Developer => self.settings.developer,
            Page::Editor => self.has(Feature::Editor),
            Page::Taskbar => IS_OFFERED,
            _ => Module::of_page(page).is_none_or(|module| self.is_on(module)),
        }
    }

    pub fn toggle_feature(&mut self, feature: Feature, cx: &mut Context<Self>) {
        if self.has(feature) {
            self.settings.closed_features.push(feature);
            match feature {
                Feature::Recorder => {
                    self.cancel_countdown(cx);
                    self.finish_video(cx);
                    self.stop_replay(cx);
                }
                Feature::Editor => self.close_editor(cx),
            }
        } else {
            self.settings.closed_features.retain(|closed| *closed != feature);
        }
        self.save_settings(cx);
        self.update_video_keys(cx);
        self.update_preview(cx);
        cx.notify();
    }

    pub fn update_video_keys(&mut self, cx: &mut Context<Self>) {
        let options = &self.settings.tools.video;
        let is_used = self.has(Feature::Recorder) && options.shortcut;
        let pauses = is_used && self.filming.is_active() && options.pause_key() != options.key();
        let key = is_used.then(|| options.key());
        if self.filming.key != key {
            self.filming.key = key;
            self.filming.taken = None;
            self.notifications.forget(Topic::Video);
        }
        self.filming.pause_key = pauses.then(|| options.pause_key());
        self.filming.replay_key = self.replay.is_running().then(|| options.replay_key());
        let others = [self.filming.pause_key, self.filming.replay_key];
        watch_video_keys([key].into_iter().chain(others).flatten().collect(), cx);
    }

    pub fn choose_video_key(&mut self, choice: KeyChoice, key: Shortcut, cx: &mut Context<Self>) {
        if matches!(key.trigger, Trigger::Mouse(_)) {
            return;
        }
        let options = &self.settings.tools.video;
        let others = match choice {
            KeyChoice::Record => [options.pause_key(), options.replay_key()],
            KeyChoice::Pause => [options.key(), options.replay_key()],
            KeyChoice::Replay => [options.key(), options.pause_key()],
        };
        let is_used = self.settings.wheel.shortcuts().contains(&key) || self.is_mod_key(key);
        if is_used || others.contains(&key) {
            self.filming.taken = Some(key);
        } else {
            self.filming.taken = None;
            self.change_tools(
                |tools| match choice {
                    KeyChoice::Record => tools.video.key = key.text(),
                    KeyChoice::Pause => tools.video.pause_key = key.text(),
                    KeyChoice::Replay => tools.video.replay_key = key.text(),
                },
                cx,
            );
            self.update_video_keys(cx);
        }
        self.stop_recording(cx);
    }

    pub fn video_key_taken(&mut self, key: Shortcut, cx: &mut Context<Self>) {
        if self.filming.taken != Some(key) {
            self.filming.taken = Some(key);
            let text = self.text("video.key_taken").replace("{shortcut}", &key.text());
            self.notifications.add(Topic::Video, self.text("menu.videos"), Some(text.into()));
            cx.notify();
        }
    }

    pub fn other_key_pressed(&mut self, key: Shortcut, cx: &mut Context<Self>) {
        if self.filming.pause_key == Some(key) {
            self.filming.toggle_pause();
            cx.notify();
        } else if self.filming.replay_key == Some(key) {
            self.save_replay(cx);
        } else if self.filming.key != Some(key) {
            self.mod_key_pressed(key, cx);
        } else if self.filming.counting().is_some() {
            self.cancel_countdown(cx);
        } else if self.filming.is_active() {
            self.finish_video(cx);
        } else {
            self.record_chosen(false, cx);
        }
    }
}
