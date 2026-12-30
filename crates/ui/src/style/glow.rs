use gpui::*;
use std::f32::consts::PI;
use super::ring::{Fading, LAYER_COUNT, Layer, Ring};
use super::{blend, faded, glow_color, glow_strength};

const LAYERS: [(f32, u32); LAYER_COUNT] = [(44., 0x07), (32., 0x0a), (22., 0x0e), (14., 0x18), (8., 0x28), (4.6, 0x50), (2.4, 0xff)];
const DIM: f32 = 0x2c as f32 / 255.;
const FULL_RADIUS: f32 = 200.;

fn layers(color: u32, strength: f32, size: f32) -> [Layer; LAYER_COUNT] {
    let halo = warm(color);
    LAYERS.map(|(width, alpha)| {
        let is_line = alpha == 0xff;
        Layer {
            width: (width * size).max(LAYERS[LAYER_COUNT - 1].0),
            color: if is_line { color } else { halo },
            alpha: if is_line { alpha } else { glow_strength((alpha as f32 * strength) as u32) },
        }
    })
}

fn warm(color: u32) -> u32 {
    let part = |shift: u32, share: u32| (((color >> shift) & 0xff) * share / 100) << shift;
    part(16, 98) | part(8, 78) | part(0, 74)
}

pub fn side_arcs(
    center: Point<Pixels>,
    radius: f32,
    end: f32,
    color: u32,
    window: &mut Window,
    cx: &mut App,
) {
    let side = radius + LAYERS[0].0 / 2. + 1.;
    let ring = Ring {
        half: (side, side.min(end)),
        radius,
        disc: None,
        layers: layers(color, 1., 1.),
        fading: Fading::Ends(end),
    };
    ring.paint(center, 1., window, cx);
}

pub struct BrightRing {
    pub radius: f32,
    pub zoom: f32,
    pub color: u32,
    pub strength: f32,
    pub inside: (u32, u32),
}

impl BrightRing {
    pub fn paint(self, center: Point<Pixels>, window: &mut Window, cx: &mut App) {
        let size = (self.radius / FULL_RADIUS).min(1.);
        let side = self.radius + LAYERS[0].0 * size / 2. + 2.;
        let ring = Ring {
            half: (side, side),
            radius: self.radius,
            disc: Some(self.inside),
            layers: layers(self.color, self.strength, size),
            fading: Fading::Corners(DIM),
        };
        ring.paint(center, self.zoom, window, cx);
    }
}

pub fn disc(center: Point<Pixels>, radius: f32, color: Background, window: &mut Window) {
    let round = point(px(radius), px(radius));
    let side = point(px(radius), px(0.));
    let mut path = PathBuilder::fill();
    path.move_to(center - side);
    path.arc_to(round, px(PI), false, true, center + side);
    path.arc_to(round, px(PI), false, true, center - side);
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

pub fn glow(color: u32, strength: u32, blur: f32) -> Vec<BoxShadow> {
    let color = faded(color, glow_strength(strength)).into();
    vec![BoxShadow::new(px(0.), px(0.), color).blur_radius(px(blur))]
}

pub fn light_line(width: f32) -> Div {
    let color = glow_color();
    let half = |angle| div().flex_1().h_full().bg(blend(angle, faded(color, 0), rgb(color)));
    div().flex().w(px(width)).h(px(2.)).child(half(90.)).child(half(270.))
}
