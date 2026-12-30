use gpui::*;
use image::{Frame, RgbaImage};
use std::cell::RefCell;
use std::f32::consts::FRAC_1_SQRT_2;
use std::sync::Arc;

pub const LAYER_COUNT: usize = 7;
const MAX_KEPT: usize = 6;

thread_local! {
    static KEPT: RefCell<Vec<(Ring, Arc<RenderImage>)>> = const { RefCell::new(Vec::new()) };
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fading {
    Corners(f32),
    Ends(f32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    pub width: f32,
    pub color: u32,
    pub alpha: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Ring {
    pub half: (f32, f32),
    pub radius: f32,
    pub disc: Option<(u32, u32)>,
    pub layers: [Layer; LAYER_COUNT],
    pub fading: Fading,
}

impl Ring {
    pub fn paint(self, center: Point<Pixels>, zoom: f32, window: &mut Window, cx: &mut App) {
        let scale = window.scale_factor();
        let ring = self.scaled(scale);
        let half = point(px(ring.half.0 / scale * zoom), px(ring.half.1 / scale * zoom));
        let area = Bounds::from_corners(center - half, center + half);
        let image = ring.image(window, cx);
        let _ = window.paint_image(area, area, Corners::default(), image, 0, false);
    }

    fn scaled(mut self, scale: f32) -> Self {
        self.half = ((self.half.0 * scale).ceil(), (self.half.1 * scale).ceil());
        self.radius *= scale;
        for layer in &mut self.layers {
            layer.width *= scale;
        }
        if let Fading::Ends(end) = &mut self.fading {
            *end *= scale;
        }
        self
    }

    fn image(self, window: &mut Window, cx: &mut App) -> Arc<RenderImage> {
        let known = KEPT.with_borrow_mut(|kept| {
            let place = kept.iter().position(|(ring, _)| *ring == self)?;
            let found = kept.remove(place);
            let image = found.1.clone();
            kept.push(found);
            Some(image)
        });
        if let Some(image) = known {
            return image;
        }
        let (width, height) = self.size();
        let picture = RgbaImage::from_raw(width, height, self.pixels()).unwrap_or_default();
        let image = Arc::new(RenderImage::new(vec![Frame::new(picture)]));
        let old = KEPT.with_borrow_mut(|kept| {
            kept.push((self, image.clone()));
            (kept.len() > MAX_KEPT).then(|| kept.remove(0))
        });
        if let Some((_, old)) = old {
            cx.drop_image(old, Some(window));
        }
        image
    }

    fn size(&self) -> (u32, u32) {
        (self.half.0 as u32 * 2, self.half.1 as u32 * 2)
    }

    fn pixels(&self) -> Vec<u8> {
        let (width, height) = self.size();
        let mut pixels = Vec::with_capacity(width as usize * height as usize * 4);
        for row in 0..height {
            for column in 0..width {
                let x = column as f32 + 0.5 - self.half.0;
                let y = row as f32 + 0.5 - self.half.1;
                pixels.extend(self.color_at(x, y));
            }
        }
        pixels
    }

    fn color_at(&self, x: f32, y: f32) -> [u8; 4] {
        let distance = x.hypot(y) - self.radius;
        let mut mixed = [0.; 4];
        if let Some((color, alpha)) = self.disc {
            cover(&mut mixed, color, alpha as f32 / 255. * (0.5 - distance).clamp(0., 1.));
        }
        if distance.abs() < self.layers[0].width / 2. + 0.5 {
            let shown = self.strength_at(x, y);
            for layer in &self.layers {
                let part = (layer.width / 2. + 0.5 - distance.abs()).clamp(0., 1.);
                cover(&mut mixed, layer.color, layer.alpha as f32 / 255. * shown * part);
            }
        }
        let [blue, green, red, alpha] = mixed;
        let whole = |part: f32| if alpha > 0. { (part / alpha * 255.).round() as u8 } else { 0 };
        [whole(blue), whole(green), whole(red), (alpha * 255.).round() as u8]
    }

    fn strength_at(&self, x: f32, y: f32) -> f32 {
        match self.fading {
            Fading::Ends(end) => (1. - y.abs() / end).max(0.),
            Fading::Corners(dim) => {
                let along = if y.abs() > x.abs() { x * y.signum() } else { y * x.signum() };
                let light = 0.5 + along / x.hypot(y).max(1.) * FRAC_1_SQRT_2;
                dim + (1. - dim) * light.clamp(0., 1.)
            }
        }
    }
}

fn cover(mixed: &mut [f32; 4], color: u32, alpha: f32) {
    let [red, green, blue] = [16, 8, 0].map(|shift| ((color >> shift) & 0xff) as f32 / 255.);
    for (part, new) in mixed.iter_mut().zip([blue, green, red, 1.]) {
        *part = *part * (1. - alpha) + new * alpha;
    }
}

#[cfg(test)]
mod tests {
    use super::{FRAC_1_SQRT_2, Fading, LAYER_COUNT, Layer, Ring};

    fn ring(fading: Fading, disc: Option<(u32, u32)>) -> Ring {
        let layer = Layer { width: 4., color: 0x102030, alpha: 255 };
        Ring { half: (60., 60.), radius: 50., disc, layers: [layer; LAYER_COUNT], fading }
    }

    #[test]
    fn a_ring_is_empty_inside_and_outside() {
        let ring = ring(Fading::Corners(1.), None);
        assert_eq!(ring.color_at(0., 0.), [0; 4]);
        assert_eq!(ring.color_at(58., 0.), [0; 4]);
        assert_eq!(ring.color_at(-50., 0.), [0x30, 0x20, 0x10, 255]);
        assert_eq!(ring.pixels().len(), 120 * 120 * 4);
    }

    #[test]
    fn a_ring_is_brightest_at_two_corners() {
        let ring = ring(Fading::Corners(0.2), Some((0, 0)));
        let place = 50. * FRAC_1_SQRT_2;
        let [bright, dim] = [(-place, -place), (place, -place)].map(|(x, y)| ring.strength_at(x, y));
        assert!((bright - 1.).abs() < 0.01 && (dim - 0.2).abs() < 0.01);
        assert_eq!(ring.strength_at(place, place), bright);
    }

    #[test]
    fn side_light_fades_toward_its_ends() {
        let ring = ring(Fading::Ends(50.), None);
        assert_eq!((ring.strength_at(50., 0.), ring.strength_at(0., -50.)), (1., 0.));
    }
}
