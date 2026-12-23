use gpui::*;
use std::f32::consts::{FRAC_1_SQRT_2, PI};
use super::{blend, faded, glow_color, glow_strength};

const LAYERS: [(f32, u32); 7] = [(44., 0x07), (32., 0x0a), (22., 0x0e), (14., 0x18), (8., 0x28), (4.6, 0x50), (2.4, 0xff)];
const DIM: u32 = 0x2c;
const FULL_RADIUS: f32 = 200.;

#[derive(Clone, Copy, PartialEq)]
pub enum Fade {
    Above,
    Below,
}

pub fn paint_glow(
    window: &mut Window,
    color: u32,
    fade: Fade,
    draw: impl Fn(&mut PathBuilder),
) {
    let angle = if fade == Fade::Above { 180. } else { 0. };
    paint_layers(window, color, (1., 1.), angle, 0, draw);
}

fn paint_layers(
    window: &mut Window,
    color: u32,
    (strength, size): (f32, f32),
    angle: f32,
    dim: u32,
    draw: impl Fn(&mut PathBuilder),
) {
    let halo = warm(color);
    for (width, alpha) in LAYERS {
        let mut path = PathBuilder::stroke(px((width * size).max(LAYERS[6].0)));
        draw(&mut path);
        let is_line = alpha == 0xff;
        let strength = (alpha as f32 * strength) as u32;
        let (color, alpha) = if is_line { (color, alpha) } else { (halo, glow_strength(strength)) };
        let gradient = blend(angle, faded(color, alpha * dim / 0xff), faded(color, alpha));
        if let Ok(path) = path.build() {
            window.paint_path(path, gradient);
        }
    }
}

fn warm(color: u32) -> u32 {
    let part = |shift: u32, share: u32| (((color >> shift) & 0xff) * share / 100) << shift;
    part(16, 98) | part(8, 78) | part(0, 74)
}

pub fn side_arcs(center: Point<Pixels>, radius: f32, reach: f32, color: u32, window: &mut Window) {
    let round = point(px(radius), px(radius));
    for side in [-1., 1.] {
        let middle = center + point(px(side * radius), px(0.));
        for (fade, way) in [(Fade::Above, -1.), (Fade::Below, 1.)] {
            let end = point(px(side * radius * reach.cos()), px(way * radius * reach.sin()));
            paint_glow(window, color, fade, |path| {
                path.move_to(middle);
                path.arc_to(round, px(0.), false, side * way > 0., center + end);
            });
        }
    }
}

pub fn bright_ring(
    center: Point<Pixels>,
    radius: f32,
    color: u32,
    strength: f32,
    window: &mut Window,
) {
    let round = point(px(radius), px(radius));
    let size = (radius / FULL_RADIUS).min(1.);
    let place = radius * FRAC_1_SQRT_2;
    let corner = |x: f32, y: f32| center + point(px(x * place), px(y * place));
    let quarters = [
        (corner(-1., -1.), corner(1., -1.), 270.),
        (corner(1., -1.), corner(1., 1.), 180.),
        (corner(1., 1.), corner(-1., 1.), 90.),
        (corner(-1., 1.), corner(-1., -1.), 0.),
    ];
    for (start, end, angle) in quarters {
        paint_layers(window, color, (strength, size), angle, DIM, |path| {
            path.move_to(start);
            path.arc_to(round, px(0.), false, true, end);
        });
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
