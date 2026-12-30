use super::corners::CornerScene;
use super::drawing::{Drawing, Piece, painted};
use super::frame::FrameScene;
use crate::taskbar::palettes::palette;
use crate::taskbar::settings::{CornerStyle, FrameStyle, MusicStyle, Shade, Tint};
use crate::taskbar::visuals::Tones;
use crate::taskbar::visuals::corners::{Model, Nook};
use crate::taskbar::visuals::frames::{Figure, Rim};
use gpui::Div;
use std::collections::HashMap;
use yncorkit_audio::Example;

const STEPS: usize = 110;
const PASSED: f32 = 1. / 30.;
const FRAME_ZOOM: f32 = 0.36;

const STANDING: [Model; 4] = [Model::Curious, Model::Crystal, Model::Page, Model::Circuit];

#[derive(Default)]
pub struct DecorStills {
    corners: HashMap<Model, Drawing>,
    frames: HashMap<Figure, Drawing>,
}

fn heard() -> impl Iterator<Item = yncorkit_audio::Sound> {
    let (mut example, music) = (Example::default(), MusicStyle::default());
    (0..STEPS).map(move |_| {
        example.step(PASSED, &music.manner(music.kind, false));
        example.sound().clone()
    })
}

impl DecorStills {
    pub fn corner(&mut self, model: Model) -> Div {
        let drawing = self.corners.entry(model).or_insert_with(|| {
            let mut style = CornerStyle { shade: Shade::Off, ..CornerStyle::default() };
            style.corners.iter_mut().for_each(|corner| corner.is_on = false);
            let nook = if STANDING.contains(&model) { Nook::BottomLeft } else { Nook::TopLeft };
            style.choose_model(nook, model);
            style.corners[nook as usize].variant = 0;
            let mut scene = CornerScene::default();
            heard().for_each(|sound| scene.step(&style, &sound, PASSED, false));
            scene.drawing(nook, &style, Tones::new(palette(Tint::Sunset)))
        });
        painted(drawing, Piece::whole(1.))
    }

    pub fn frame(&mut self, figure: Figure, [width, height]: [f32; 2]) -> Div {
        let drawing = self.frames.entry(figure).or_insert_with(|| {
            let mut style = FrameStyle { shadow: 0, ..FrameStyle::default() };
            style.choose_figure(figure);
            let rim = Rim::new(width / FRAME_ZOOM, height / FRAME_ZOOM, style.thickness as f32);
            let mut scene = FrameScene::default();
            heard().for_each(|sound| scene.step(&style, &rim, &sound, PASSED, false));
            scene.drawing(&style, rim, [0., 0.], FRAME_ZOOM, Tones::new(palette(Tint::Sunset)))
        });
        painted(drawing, Piece::whole(1.))
    }
}
