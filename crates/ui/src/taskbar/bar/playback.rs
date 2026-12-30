use super::music::Music;
use super::state::Bar;
use crate::taskbar::palettes::wanted_tones;
use crate::taskbar::settings::{AtRest, Part, Place, Saving, Tint};
use crate::taskbar::tints::sleeve_of;
use crate::wheel::Playing;
use gpui::*;
use std::time::Duration;
use yncorkit_platform::overlay;

impl Bar {
    pub(super) fn uses_players(&self) -> bool {
        let style = self.style();
        let has_music = self.has_music();
        style.parts.has(Part::Media)
            || has_music && (style.music.tint == Tint::Cover || style.music.changes || self.kind.reads_song())
    }

    pub(super) fn follow_players(&mut self, cx: &mut Context<Self>) {
        if !self.uses_players() {
            (self.playing, self._playing) = (None, None);
            return;
        }
        if self.playing.is_some() {
            return;
        }
        let playing = cx.new(Playing::new);
        self._playing = Some(cx.observe(&playing, |this, playing, cx| {
            let playing = playing.read(cx);
            let song = playing.first().map(|player| player.title.clone());
            let picture = playing.picture();
            let known = picture.as_ref().map_or(0, |picture| picture.id);
            let old = this.song.clone();
            let song = song.map(|song| (song, known));
            if old != song {
                let is_new = old.as_ref().map(|(name, _)| name) != song.as_ref().map(|(name, _)| name);
                if is_new && old.is_some() && song.is_some() && this.style().music.changes {
                    this.kind = this.kind.after();
                }
                this.song = song;
                this.sleeve = picture.and_then(|picture| sleeve_of(&picture.bytes));
                this.tell_song();
                this.show_resting_music(cx);
            }
            cx.notify();
        }));
        self.playing = Some(playing);
    }

    pub fn has_music(&self) -> bool {
        let style = self.style();
        let is_saved = self.facts.saves_power && style.music.on_battery == Saving::Off;
        let is_wanted = style.parts.has(Part::Music) || style.music.place == Place::Behind;
        is_wanted && !is_saved && !self.is_plain && overlay::animations_enabled()
    }

    pub fn shows_music(&self) -> bool {
        let is_heard = self.music.as_ref().is_some_and(Music::is_heard);
        self.music.is_some() && (is_heard || self.style().music.at_rest == AtRest::Stay)
    }

    pub(super) fn rest_music(&mut self) {
        (self._music, self._heard, self.music) = (None, None, None);
    }

    pub(super) fn follow_music(&mut self, cx: &mut Context<Self>) {
        if !self.has_music() {
            return self.rest_music();
        }
        if self.music.is_some() {
            return;
        }
        let (sender, heard) = async_channel::unbounded();
        self.music = Some(Music::new(self.kind, move || {
            let _ = sender.try_send(());
        }));
        self.tell_song();
        self._heard = Some(cx.spawn(async move |this, cx| {
            while heard.recv().await.is_ok() {
                let is_there = this.update(cx, |this, cx| {
                    if let Some(music) = &mut this.music {
                        music.woke();
                    }
                    this.play(cx);
                });
                if is_there.is_err() {
                    return;
                }
            }
        }));
        self.play(cx);
    }

    pub(super) fn show_resting_music(&mut self, cx: &mut Context<Self>) {
        if self.style().music.at_rest == AtRest::Stay
            && let Some(music) = &mut self.music
        {
            music.woke();
            self.play(cx);
        }
    }

    pub(super) fn tell_song(&self) {
        if let Some(music) = &self.music {
            let song = self.song.as_ref().filter(|_| !self.look.is_streaming);
            let words = song.map(|(song, _)| song.clone()).unwrap_or_default();
            let words = if self.look.language == "tr" { words.replace('i', "İ") } else { words };
            music.tell(words.into(), self.sleeve.as_ref().map(|sleeve| sleeve.mosaic));
        }
    }

    pub(super) fn play(&mut self, cx: &mut Context<Self>) {
        self._music = Some(cx.spawn(async move |this, cx| {
            loop {
                let wait = this.update(cx, |this, cx| this.step_music(cx));
                let Ok(Some(wait)) = wait else {
                    return;
                };
                cx.background_executor().timer(wait).await;
            }
        }));
    }

    pub(super) fn step_music(&mut self, cx: &mut Context<Self>) -> Option<Duration> {
        if !self.has_music() {
            self.music = None;
            cx.notify();
            return None;
        }
        let style = self.look.settings.style.music.clone();
        let saves = self.facts.saves_power;
        let player = self.playing.as_ref().and_then(|playing| playing.read(cx).first());
        let place = player.filter(|player| !player.length.is_zero());
        let place = place.map(|player| player.position.as_secs_f32() / player.length.as_secs_f32());
        let wanted = wanted_tones(&style, self.sleeve.as_ref().map(|sleeve| sleeve.colors), &self.tones);
        let (kind, was_heard) = (self.kind, self.music.as_ref().is_some_and(Music::is_heard));
        let music = self.music.as_mut()?;
        music.step(&style, kind, wanted, place, saves);
        if was_heard || music.is_heard() {
            cx.notify();
        }
        Some(music.pause(&style, saves))
    }
}
