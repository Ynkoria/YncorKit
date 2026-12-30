use gpui::*;
use image::{Frame, RgbaImage};
use std::sync::Arc;
use super::Editor;
use crate::main_window::{MainWindow, Page};
use yncorkit_platform::journal;
use yncorkit_editor::{Player, Shown};
use yncorkit_video::{Picture, Result};

const ROOM: (u32, u32) = (960, 540);

impl Editor {
    pub fn go_to(&mut self, frame: u64) {
        self.frame = frame.min(self.film.last());
        self.last_change = None;
        if let Some(player) = &self.player {
            player.go_to(self.frame);
        }
        self.follow_mark();
    }

    pub fn play(&mut self, is_on: bool) {
        if is_on && self.frame >= self.film.last() {
            self.go_to(0);
        }
        self.is_playing = is_on;
        if let Some(player) = &self.player {
            player.play(is_on);
        }
    }

    fn show(&mut self, shown: Shown, cx: &mut App) {
        let has_ended = self.is_playing && !shown.is_playing && shown.frame >= self.film.last();
        self.frame = shown.frame;
        self.is_playing = shown.is_playing;
        if has_ended && self.is_looping {
            self.play(true);
        }
        if self.is_playing {
            self.follow_mark();
        }
        if let Some(picture) = shown.picture.and_then(drawable)
            && let Some(old) = self.picture.replace(picture)
        {
            cx.drop_image(old, None);
        }
    }
}

impl MainWindow {
    pub fn wake_editor(&mut self, cx: &mut Context<Self>) {
        if self.page != Page::Editor || self.streaming() {
            return;
        }
        let Some(editor) = self.editor.as_mut().filter(|editor| editor.player.is_none()) else {
            return;
        };
        let (sender, shown) = async_channel::unbounded();
        let player = Player::open(ROOM, move |shown| {
            let _ = sender.try_send(shown);
        });
        match player {
            Ok(player) => {
                player.change(editor.film.clone(), editor.frame);
                editor.player = Some(player);
                editor._watching = Some(watch(shown, cx));
            }
            Err(error) => journal::note(format_args!("Could not start the player: {error}")),
        }
    }

    pub fn rest_editor(&mut self, cx: &mut Context<Self>) {
        if let Some(editor) = &mut self.editor {
            editor._watching = None;
            editor.player = None;
            editor.is_playing = false;
            if let Some(picture) = editor.picture.take() {
                cx.drop_image(picture, None);
            }
        }
    }

    pub fn move_film(&mut self, frame: u64, cx: &mut Context<Self>) {
        if let Some(editor) = &mut self.editor {
            editor.go_to(frame);
            cx.notify();
        }
        self.look_closer(cx);
    }

    pub fn pause_film(&mut self, cx: &mut Context<Self>) {
        if let Some(editor) = self.editor.as_mut().filter(|editor| editor.is_playing) {
            editor.play(false);
            cx.notify();
        }
        self.look_closer(cx);
    }

    pub fn toggle_film(&mut self, cx: &mut Context<Self>) {
        self.wake_editor(cx);
        if let Some(editor) = &mut self.editor {
            editor.play(!editor.is_playing);
            cx.notify();
        }
        self.look_closer(cx);
    }
}

fn watch(shown: async_channel::Receiver<Result<Shown>>, cx: &mut Context<MainWindow>) -> Task<()> {
    cx.spawn(async move |this, cx| {
        while let Ok(mut last) = shown.recv().await {
            while let Ok(newer) = shown.try_recv() {
                last = joined(last, newer);
            }
            let updated = this.update(cx, |this, cx| {
                match (last, &mut this.editor) {
                    (Ok(last), Some(editor)) => editor.show(last, cx),
                    (Err(error), editor) => {
                        if let Some(editor) = editor {
                            editor.player = None;
                            editor.is_playing = false;
                        }
                        journal::note(format_args!("Could not play the video: {error}"));
                        this.show_problem("editor.unreadable", cx);
                    }
                    _ => {}
                }
                cx.notify();
            });
            if updated.is_err() {
                return;
            }
        }
    })
}

fn joined(older: Result<Shown>, newer: Result<Shown>) -> Result<Shown> {
    let (older, mut newer) = (older?, newer?);
    newer.picture = newer.picture.or(older.picture);
    Ok(newer)
}

pub fn drawable(picture: Picture) -> Option<Arc<RenderImage>> {
    let picture = RgbaImage::from_raw(picture.width, picture.height, picture.pixels)?;
    Some(Arc::new(RenderImage::new(vec![Frame::new(picture)])))
}
