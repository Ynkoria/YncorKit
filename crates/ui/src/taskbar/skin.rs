use super::surface::{Body, FALL, Surface};
use crate::style::{blend, faded};
use gpui::*;

const EDGE: u32 = 0x757575;

pub fn alpha(part: f32) -> u32 {
    (part.clamp(0., 1.) * 255.).round() as u32
}

pub fn tinted(ink: u32, part: f32) -> Rgba {
    faded(ink, alpha(part))
}

pub struct Skin {
    pub corner: f32,
    pub is_top: bool,
}

impl Skin {
    pub fn paint(&self, surface: &Surface, area: Bounds<Pixels>, window: &mut Window) {
        match &surface.body {
            Body::Empty => {}
            Body::Plain { first, second, angle, alpha: part } => {
                let color: Background = if first == second {
                    tinted(*first, *part).into()
                } else {
                    blend(*angle, tinted(*first, *part), tinted(*second, *part))
                };
                window.paint_quad(fill(area, color).corner_radii(px(self.corner)));
            }
            Body::Tones(tones) => self.paint_tones(tones, area, window),
            Body::Glow { tones, base } => {
                self.paint_tones(tones, area, window);
                let angle = if self.is_top { 0. } else { 180. };
                let fall = blend(angle, faded(*base, 0), tinted(*base, FALL));
                window.paint_quad(fill(area, fall).corner_radii(px(self.corner)));
            }
        }
        let (shade, part) = surface.veil;
        if part > 0. {
            window.paint_quad(fill(area, tinted(shade, part)).corner_radii(px(self.corner)));
        }
        if surface.has_edge && self.corner <= 0. {
            let top = if self.is_top { area.bottom() - px(1.) } else { area.top() };
            let line = bounds(point(area.left(), top), size(area.size.width, px(1.)));
            window.paint_quad(fill(line, tinted(EDGE, 0.4)));
        }
        if surface.has_border {
            let line = tinted(surface.ink, 0.16);
            window.paint_quad(quad(
                area,
                px(self.corner),
                transparent_black(),
                px(1.),
                line,
                BorderStyle::default(),
            ));
        }
        if let Some(light) = surface.light {
            self.paint_light(light, area, window);
        }
    }

    fn paint_light(&self, light: u32, area: Bounds<Pixels>, window: &mut Window) {
        let inset = px(self.corner);
        let top = if self.is_top { area.bottom() - px(1.5) } else { area.top() };
        let half = (area.size.width - inset * 2.) / 2.;
        for (place, angle) in [(px(0.), 90.), (half, 270.)] {
            let line = bounds(point(area.left() + inset + place, top), size(half, px(1.5)));
            window.paint_quad(fill(line, blend(angle, faded(light, 0), rgb(light))));
        }
    }

    fn paint_tones(&self, tones: &[u32], area: Bounds<Pixels>, window: &mut Window) {
        let cells = tones.len().saturating_sub(1);
        let corner = px(self.corner).min(area.size.height / 2.);
        for cell in 0..cells {
            let edge = |cell: usize| (area.size.width * (cell as f32 / cells as f32)).round();
            let (left, right) = (edge(cell), edge(cell + 1));
            let place = bounds(point(area.left() + left, area.top()), size(right - left, area.size.height));
            let [first, last] = [cell == 0, cell + 1 == cells].map(|is_end| if is_end { corner } else { px(0.) });
            let corners = Corners { top_left: first, bottom_left: first, top_right: last, bottom_right: last };
            let color = blend(90., rgb(tones[cell]), rgb(tones[cell + 1]));
            window.paint_quad(fill(place, color).corner_radii(corners));
        }
    }
}
