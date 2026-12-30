use gpui::*;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use super::{Editor, drawable};
use crate::main_window::MainWindow;
use yncorkit_platform::journal;
use yncorkit_video::pictures;

const SLOT: f32 = 92.;
const BLURRED: f32 = 2.;
const STRIP_PICTURES: f32 = 12.;
const THUMBNAIL: (u32, u32) = (160, 90);
const MOST_KEPT: usize = 240;
const CALM: Duration = Duration::from_millis(120);

type Key = (Arc<PathBuf>, u64);

#[derive(Default)]
pub struct Closer {
    pictures: HashMap<Key, Arc<RenderImage>>,
    missing: Vec<Key>,
    wish: Arc<()>,
    _reading: Option<Task<()>>,
}

pub struct Slot {
    pub passed: u64,
    pub count: u64,
    pub picture: Option<Arc<RenderImage>>,
    key: Key,
}

impl Closer {
    pub fn close(self, cx: &mut App) {
        for picture in self.pictures.into_values() {
            cx.drop_image(picture, None);
        }
    }

    fn forget_unseen(&mut self, wanted: &[Key], cx: &mut App) {
        if self.pictures.len() <= MOST_KEPT {
            return;
        }
        let unseen: Vec<_> =
            self.pictures.keys().filter(|key| !wanted.contains(key)).cloned().collect();
        for key in unseen {
            if let Some(picture) = self.pictures.remove(&key) {
                cx.drop_image(picture, None);
            }
        }
    }
}

impl Editor {
    pub fn slots(&self, index: usize) -> Vec<Slot> {
        let Some(piece) = self.film.pieces.get(index) else {
            return Vec::new();
        };
        let whole = piece.count as f32 / f32::max(1., (piece.end - piece.start) as f32);
        let length = self.film.length_of(piece);
        let strip = whole * length as f32 * self.frame_width() / STRIP_PICTURES;
        if strip < SLOT * BLURRED {
            return Vec::new();
        }
        let step = (SLOT / self.frame_width()).ceil().max(1.) as u64;
        let start = self.film.start_of(index);
        let (first, last) = self.seen();
        let (first, last) = (first.saturating_sub(start), last.saturating_sub(start).min(length));
        (first / step * step..last)
            .step_by(step as usize)
            .map(|passed| {
                let key = (piece.path.clone(), self.film.source_of(piece, passed));
                let picture = self.closer.pictures.get(&key).cloned();
                Slot { passed, count: step.min(length - passed), picture, key }
            })
            .collect()
    }
}

impl MainWindow {
    pub fn look_closer(&mut self, cx: &mut Context<Self>) {
        let Some(editor) = self.editor.as_mut().filter(|editor| !editor.is_playing) else {
            return;
        };
        let slots: Vec<_> =
            (0..editor.film.pieces.len()).flat_map(|index| editor.slots(index)).collect();
        let wanted: Vec<_> = slots.iter().map(|slot| slot.key.clone()).collect();
        let missing = slots.into_iter().filter(|slot| slot.picture.is_none());
        let missing: Vec<_> = missing.map(|slot| slot.key).collect();
        let path = missing.first().map(|(path, _)| path.clone());
        let same = missing.iter().filter(|(found, _)| Some(found) == path.as_ref());
        let mut frames: Vec<_> = same.map(|(_, frame)| *frame).collect();
        frames.sort_unstable();
        frames.dedup();
        let keys: Vec<_> =
            path.iter().flat_map(|path| frames.iter().map(|frame| (path.clone(), *frame))).collect();
        if keys == editor.closer.missing {
            return;
        }
        editor.closer.forget_unseen(&wanted, cx);
        editor.closer.missing = keys.clone();
        let Some(path) = path else {
            editor.closer._reading = None;
            return;
        };
        let known = editor.film.pieces.iter().find(|piece| piece.path == path);
        let Some(times) = known.map(|piece| {
            frames.iter().map(|frame| piece.middle_of(*frame)).collect::<Vec<Duration>>()
        }) else {
            return;
        };
        editor.closer.wish = Arc::new(());
        let wish = Arc::downgrade(&editor.closer.wish);
        let calm = cx.background_executor().timer(CALM);
        let job = cx.background_spawn(async move {
            calm.await;
            let mut found = Vec::new();
            let read = pictures(&path, &times, THUMBNAIL, |number, picture| {
                found.extend(drawable(picture).map(|picture| (keys[number].clone(), picture)));
                wish.strong_count() > 0
            });
            read.map(|()| found)
        });
        editor.closer._reading = Some(cx.spawn(async move |this, cx| {
            let found = job.await;
            let _ = this.update(cx, |this, cx| {
                match (found, &mut this.editor) {
                    (Ok(found), Some(editor)) => {
                        editor.closer.pictures.extend(found);
                        cx.notify();
                        this.look_closer(cx);
                    }
                    (Err(error), _) => {
                        journal::note(format_args!("Could not show the frames: {error}"));
                    }
                    _ => {}
                }
            });
        }));
    }
}
