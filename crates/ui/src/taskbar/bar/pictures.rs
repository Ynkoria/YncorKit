use super::Bar;
use gpui::*;
use image::{Frame, RgbaImage};
use std::collections::HashMap;
use std::sync::Arc;
use yncorkit_platform::bar::{Picture, icon_of};

const MOST: usize = 160;
const SMALLEST: u32 = 16;

type Key = (String, u32);

#[derive(Default)]
pub struct Pictures {
    known: HashMap<Key, Option<Arc<RenderImage>>>,
}

impl Bar {
    pub fn picture(&mut self, target: &str, side: f32, cx: &mut Context<Self>) -> Option<Arc<RenderImage>> {
        let scale = self.state.as_ref().map_or(1., |state| state.scale);
        let key = (target.to_owned(), ((side * scale).round() as u32).max(SMALLEST));
        if let Some(known) = self.pictures.known.get(&key) {
            return known.clone();
        }
        if self.pictures.known.len() >= MOST {
            self.forget_pictures(cx);
        }
        self.pictures.known.insert(key.clone(), None);
        let wanted = key.clone();
        let job = cx.background_spawn(async move { icon_of(&wanted.0, wanted.1).and_then(drawable) });
        cx.spawn(async move |this, cx| {
            let picture = job.await;
            let _ = this.update(cx, |this, cx| {
                this.pictures.known.insert(key, picture);
                cx.notify();
            });
        })
        .detach();
        None
    }

    pub fn forget_pictures(&mut self, cx: &mut Context<Self>) {
        let old: Vec<_> = self.pictures.known.drain().filter_map(|(_, picture)| picture).collect();
        cx.defer(move |cx| old.into_iter().for_each(|picture| cx.drop_image(picture, None)));
    }
}

pub fn drawable(picture: Picture) -> Option<Arc<RenderImage>> {
    let picture = RgbaImage::from_raw(picture.width, picture.height, picture.pixels)?;
    Some(Arc::new(RenderImage::new(vec![Frame::new(picture)])))
}
