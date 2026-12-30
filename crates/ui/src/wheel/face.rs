use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::opening::Part;
use super::words::Label;
use super::{Moment, Shape, WheelSettings};

const MARGIN: f32 = 0.116;
const SMALLEST_MARGIN: f32 = 22.;
pub const RING: f32 = 1.064;

const RING_STRENGTH: f32 = 1.54;
const FULL_RADIUS: f32 = 190.;
const COMPACT_RADIUS: f32 = 140.;

pub fn margin(radius: f32) -> f32 {
    (radius * MARGIN).max(SMALLEST_MARGIN)
}

pub fn largest_radius(half: f32) -> f32 {
    (half - SMALLEST_MARGIN).min(half / (1. + MARGIN))
}
const GLOW: [(f32, u32); 6] =
    [(26., 0x07), (19., 0x0a), (13., 0x10), (8., 0x1c), (5., 0x38), (3., 0x60)];

pub struct Face<'a> {
    pub settings: &'a WheelSettings,
    pub labels: &'a [SharedString],
    pub highlighted: Option<usize>,
    pub radius: f32,
    pub moment: Moment,
}

impl Face<'_> {
    pub fn view(self) -> Div {
        let side = 2. * (self.radius + margin(self.radius));
        let moment = self.moment;
        let zoom = moment.zoom();
        let shape = Shape {
            count: self.settings.slices.len(),
            radius: self.radius * zoom,
            center: self.settings.center_scale(),
        };
        let (light, fill) = (glow_color(), accent_color());
        let alpha = glass_alpha();
        let highlighted = self.highlighted;
        let ring = BrightRing {
            radius: self.radius * RING,
            zoom: zoom * moment.ring().reach,
            color: light,
            strength: RING_STRENGTH,
            inside: (tone(0x1c191d), alpha),
        };
        let ring = canvas(
            |_, _, _| (),
            move |bounds, _, window, cx| ring.paint(bounds.center(), window, cx),
        );
        let slices = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                for slice in (0..shape.count).filter(|slice| Some(*slice) != highlighted) {
                    let part = moment.slice(slice, shape.count);
                    paint_slice(shape, slice, part, bounds.center(), alpha, None, window);
                }
                if let Some(slice) = highlighted {
                    let chosen = Some((light, fill));
                    paint_slice(shape, slice, Part::OPEN, bounds.center(), alpha, chosen, window);
                }
            },
        );
        let still = Shape { radius: self.radius, ..shape };
        let parts: Vec<_> = (0..shape.count)
            .map(|slice| match self.highlighted {
                Some(chosen) if chosen == slice => Part::OPEN,
                _ => moment.slice(slice, shape.count),
            })
            .collect();
        let labels: Vec<_> = match self.is_compact() {
            true => Vec::new(),
            false => self
                .labels
                .iter()
                .take(shape.count)
                .enumerate()
                .map(|(slice, name)| Label::new(name, still, slice, self.scale()))
                .collect(),
        };
        let icons: Vec<_> = parts
            .iter()
            .enumerate()
            .map(|(slice, part)| {
                let edge = labels.get(slice).map_or(self.radius, Label::inner_edge) * zoom;
                self.icon(shape, slice, edge, *part, side / 2.)
            })
            .collect();
        let words = canvas(
            |_, _, _| (),
            move |bounds, _, window, cx| {
                for (label, part) in labels.iter().zip(&parts) {
                    label.paint(bounds.center(), *part, zoom, window, cx);
                }
            },
        );
        div()
            .relative()
            .flex_shrink_0()
            .size(px(side))
            .child(
                div()
                    .absolute()
                    .size_full()
                    .opacity(moment.ring().strength)
                    .child(ring.size_full()),
            )
            .child(slices.absolute().size_full())
            .children(icons)
            .child(words.absolute().size_full())
            .child(self.center(shape, side / 2., alpha))
    }

    fn icon(&self, shape: Shape, slice: usize, edge: f32, part: Part, middle: f32) -> Div {
        let size = match self.is_compact() {
            true => self.radius * 0.24,
            false => (31. * self.scale())
                .min(self.radius * 0.175)
                .min((edge - shape.inner_radius()) * 0.7),
        };
        let (x, y) = shape.icon_position(slice, edge, part);
        div()
            .opacity((part.strength * part.reach).min(1.))
            .absolute()
            .left(px(middle + x - size / 2.))
            .top(px(middle + y - size / 2.))
            .size(px(size))
            .children(self.settings.slices.get(slice).map(|tool| {
                tool.wheel_icon().size(px(size)).text_color(rgb(tinted(0xe0aea3)))
            }))
    }

    fn scale(&self) -> f32 {
        (self.radius / FULL_RADIUS).clamp(0.78, 2.)
    }

    fn is_compact(&self) -> bool {
        self.radius.min(self.settings.radius()) < COMPACT_RADIUS
    }

    fn name(&self, slice: usize, size: f32) -> Div {
        div()
            .text_size(font_size(size))
            .line_height(px(size * 15. / 13.))
            .text_center()
            .text_color(rgb(text_color()))
            .font_weight(FontWeight::MEDIUM)
            .children(self.labels.get(slice).cloned())
    }

    fn center(&self, shape: Shape, middle: f32, alpha: u32) -> Div {
        let part = self.moment.center();
        let radius = shape.center_radius() * part.reach;
        let name = self.highlighted.filter(|_| self.is_compact());
        let content = match name {
            Some(slice) => self.name(slice, 10.5).into_any_element(),
            None => logo(self.radius / shape.radius * shape.center_radius() * 1.24).into_any_element(),
        };
        div()
            .opacity(part.strength)
            .absolute()
            .left(px(middle - radius))
            .top(px(middle - radius))
            .size(px(2. * radius))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .border_1()
            .border_color(rgb(tone(0x5a585d)))
            .bg(faded(tone(0x353337), alpha))
            .child(content)
    }
}

fn paint_slice(
    shape: Shape,
    slice: usize,
    part: Part,
    center: Point<Pixels>,
    alpha: u32,
    accent: Option<(u32, u32)>,
    window: &mut Window,
) {
    let faded = |color: u32, alpha: u32| faded(color, (alpha as f32 * part.strength) as u32);
    let mut paint = |builder: PathBuilder, color: Background| {
        if let Some(path) = shape.slice_path(slice, part, center, builder) {
            window.paint_path(path, color);
        }
    };
    if let Some((accent, _)) = accent {
        let halo = (shape.radius / FULL_RADIUS).min(1.);
        for (width, strength) in GLOW {
            let color = faded(accent, glow_strength(strength));
            paint(PathBuilder::stroke(px(width * halo)), color.into());
        }
    }
    let (_, height) = shape.edge_position(slice);
    let height = 0.5 + 0.5 * height / shape.radius;
    let sheen = glass();
    let shine = |place: f32| {
        let part = |high: f32, low: f32| (high + (low - high) * (0.5 + (place - 0.5) * sheen).clamp(0., 1.)) as u32;
        let color = (part(70., 42.) << 16) | (part(63., 42.) << 8) | part(66., 47.);
        faded(tone(color), alpha)
    };
    let fill = linear_gradient(
        180.,
        linear_color_stop(shine(height - 0.2), 0.),
        linear_color_stop(shine(height + 0.2), 1.),
    );
    paint(PathBuilder::fill(), fill);
    match accent {
        Some((accent, fill)) => {
            paint(PathBuilder::fill(), faded(fill, 0x4c).into());
            paint(PathBuilder::stroke(px(2.)), rgb(accent).into());
        }
        None => paint(PathBuilder::stroke(px(1.2)), faded(tone(0x5d5b60), alpha).into()),
    }
}
