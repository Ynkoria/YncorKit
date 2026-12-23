use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::{Shape, WheelSettings};

pub const MARGIN: f32 = 22.;
pub const RING: f32 = 1.064;

const RING_STRENGTH: f32 = 1.54;
const FULL_RADIUS: f32 = 190.;
const COMPACT_RADIUS: f32 = 140.;
const LABEL_WIDTH: f32 = 96.;
const LABEL_HEIGHT: f32 = 64.;
const GLOW: [(f32, u32); 6] =
    [(26., 0x07), (19., 0x0a), (13., 0x10), (8., 0x1c), (5., 0x38), (3., 0x60)];

pub struct Face<'a> {
    pub settings: &'a WheelSettings,
    pub labels: &'a [SharedString],
    pub highlighted: Option<usize>,
    pub radius: f32,
    pub progress: f32,
}

impl Face<'_> {
    pub fn view(self) -> Div {
        let side = 2. * (self.radius + MARGIN);
        let shape = Shape {
            count: self.settings.slices.len(),
            radius: self.radius * (0.9 + 0.1 * self.progress),
        };
        let (light, fill) = (glow_color(), accent_color());
        let alpha = glass_alpha();
        let highlighted = self.highlighted;
        let slices = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let (middle, edge) = (bounds.center(), shape.radius * RING);
                disc(middle, edge, faded(tone(0x1c191d), alpha).into(), window);
                bright_ring(middle, edge, light, RING_STRENGTH, window);
                for slice in (0..shape.count).filter(|slice| Some(*slice) != highlighted) {
                    paint_slice(shape, slice, bounds.center(), alpha, None, window);
                }
                if let Some(slice) = highlighted {
                    paint_slice(shape, slice, bounds.center(), alpha, Some((light, fill)), window);
                }
            },
        );
        let labels: Vec<_> = (0..shape.count)
            .map(|slice| self.label(shape, slice, side / 2.))
            .collect();
        div()
            .relative()
            .flex_shrink_0()
            .size(px(side))
            .child(slices.absolute().size_full())
            .children(labels)
            .child(self.center(shape, side / 2., alpha))
            .opacity(0.4 + 0.6 * self.progress)
    }

    fn label(&self, shape: Shape, slice: usize, middle: f32) -> Div {
        let zoom = (self.radius / FULL_RADIUS).clamp(0.78, 2.);
        let width = (LABEL_WIDTH * zoom).min(self.radius * 0.55);
        let height = LABEL_HEIGHT * zoom;
        let is_compact = self.is_compact();
        let icon_size = if is_compact {
            self.radius * 0.24
        } else {
            (29. * zoom).min(self.radius * 0.165)
        };
        let (x, y) = shape.label_position(slice);
        div()
            .absolute()
            .left(px(middle + x - width / 2.))
            .top(px(middle + y - height / 2.))
            .w(px(width))
            .h(px(height))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(3. * zoom))
            .children(self.settings.slices.get(slice).map(|tool| {
                tool.wheel_icon().size(px(icon_size)).text_color(rgb(tinted(0xe0aea3)))
            }))
            .when(!is_compact, |label| label.child(self.name(slice, 13. * zoom)))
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
        let radius = shape.center_radius();
        let name = self.highlighted.filter(|_| self.is_compact());
        let content = match name {
            Some(slice) => self.name(slice, 10.5).into_any_element(),
            None => logo(radius * 1.24).into_any_element(),
        };
        div()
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
    center: Point<Pixels>,
    alpha: u32,
    accent: Option<(u32, u32)>,
    window: &mut Window,
) {
    let mut paint = |builder: PathBuilder, color: Background| {
        if let Some(path) = shape.slice_path(slice, center, builder) {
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
