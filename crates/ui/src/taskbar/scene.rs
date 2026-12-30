use super::palettes::palette;
use super::settings::Tint;
use super::visuals::{Cover, Kind, Pen, Stage, Tones, Visual};
use gpui::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use yncorkit_audio::Sound;

const COLOR_TIME: f32 = 0.6;
const SMALLEST: Pixels = px(8.);

struct Shown {
    kind: Kind,
    visual: Box<dyn Visual>,
    tones: Tones,
    drift: f32,
    words: SharedString,
    cover: Option<Cover>,
}

pub struct Scene {
    shown: Rc<RefCell<Shown>>,
    size: Rc<Cell<Size<Pixels>>>,
}

#[derive(Clone, Copy)]
pub struct Step {
    pub kind: Kind,
    pub variant: u32,
    pub tones: [u32; 3],
    pub passed: f32,
    pub drift: f32,
    pub is_calm: bool,
}

impl Scene {
    pub fn new(kind: Kind) -> Self {
        let shown = Shown {
            kind,
            visual: kind.create(),
            tones: Tones::new(palette(Tint::Sunset)),
            drift: 0.,
            words: SharedString::default(),
            cover: None,
        };
        Self { shown: Rc::new(RefCell::new(shown)), size: Rc::default() }
    }

    pub fn tell(&self, words: SharedString, cover: Option<Cover>) {
        let mut shown = self.shown.borrow_mut();
        (shown.words, shown.cover) = (words, cover);
    }

    pub fn step(&self, sound: &Sound, step: Step) {
        let Step { kind, variant, tones, passed, drift, is_calm } = step;
        let size = self.size.get();
        let mut shown = self.shown.borrow_mut();
        let shown = &mut *shown;
        if shown.kind != kind {
            (shown.kind, shown.visual) = (kind, kind.create());
        }
        shown.drift = if drift > 0. { (shown.drift + drift * passed).fract() } else { 0. };
        shown.tones = shown.tones.mix(&Tones::new(tones).turned(shown.drift), 1. - (-passed / COLOR_TIME).exp());
        if size.width > SMALLEST && size.height > SMALLEST {
            let zoom = kind.zoom(size.height.into());
            let (words, cover) = (shown.words.as_ref(), shown.cover.as_ref());
            let stage = Stage { words, cover, ..stage_of(size, zoom, passed, variant, is_calm) };
            shown.visual.step(sound, &stage);
        }
    }

    pub fn canvas(&self, sound: &Sound, variant: u32) -> impl IntoElement + use<> {
        let (shown, size, sound) = (self.shown.clone(), self.size.clone(), sound.clone());
        canvas(
            move |area, _, _| size.set(area.size),
            move |area, (), window, cx| {
                let shown = shown.borrow();
                let zoom = shown.kind.zoom(area.size.height.into());
                let (words, cover) = (shown.words.as_ref(), shown.cover.as_ref());
                let stage = Stage { words, cover, ..stage_of(area.size, zoom, 0., variant, false) };
                window.with_content_mask(Some(ContentMask { bounds: area }), |window| {
                    Pen::new(window, cx, area.origin).moved([0., 0.], 0., [zoom, zoom], |pen| {
                        shown.visual.paint(&sound, &stage, &shown.tones, pen);
                    });
                });
            },
        )
        .size_full()
    }
}

fn stage_of(size: Size<Pixels>, zoom: f32, passed: f32, variant: u32, is_calm: bool) -> Stage<'static> {
    let [width, height]: [f32; 2] = [size.width.into(), size.height.into()];
    Stage { width: width / zoom, height: height / zoom, passed, variant, is_calm, words: "", cover: None }
}
