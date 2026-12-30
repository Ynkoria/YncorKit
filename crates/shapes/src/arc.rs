use crate::{Point, Quad, Transform, at};
use std::f32::consts::{FRAC_PI_4, TAU};

const OFF_AT_EIGHTH: f32 = 0.00314;

#[derive(Clone, Copy, Debug)]
pub struct Arc {
    pub from: Point,
    pub radii: Point,
    pub tilt: f32,
    pub large: bool,
    pub clockwise: bool,
    pub to: Point,
}

impl Arc {
    pub fn quads(&self, close: f32, mut found: impl FnMut(Quad)) {
        let radii = at(self.radii.x.abs(), self.radii.y.abs());
        if self.from == self.to {
            return;
        }
        if radii.x < 1e-6 || radii.y < 1e-6 {
            return found(Quad::line(self.from, self.to));
        }
        let round = Transform::rotation(-self.tilt).then(Transform::scale(radii.x.recip(), radii.y.recip()));
        let (from, to) = (round.apply(self.from), round.apply(self.to));
        let half = (to - from) * 0.5;
        let reach = half.length();
        let grow = reach.max(1.);
        let mut away = (1. - (reach / grow).powi(2)).max(0.).sqrt() * grow / reach;
        if self.large == self.clockwise {
            away = -away;
        }
        let center = from + half + at(-half.y, half.x) * away;
        let start = (from.y - center.y).atan2(from.x - center.x);
        let mut turn = (to.y - center.y).atan2(to.x - center.x) - start;
        if self.clockwise && turn < 0. {
            turn += TAU;
        } else if !self.clockwise && turn > 0. {
            turn -= TAU;
        }
        let back = Transform::scale(radii.x, radii.y).then(Transform::rotation(self.tilt));
        let off = radii.x.max(radii.y) * grow * OFF_AT_EIGHTH;
        let widest = FRAC_PI_4 * (close / off).powf(0.25).min(1.);
        let parts = (turn.abs() / widest - 1e-3).ceil().max(1.);
        let step = turn / parts;
        let far = grow / (step / 2.).cos();
        let place = |angle: f32, away: f32| back.apply(center + at(angle.cos(), angle.sin()) * away);
        let mut last = self.from;
        for part in 1..=parts as u32 {
            let end = start + step * part as f32;
            let to = if part == parts as u32 { self.to } else { place(end, grow) };
            found(Quad { from: last, over: place(end - step / 2., far), to });
            last = to;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn farthest(arc: Arc, center: Point, radius: f32) -> (f32, usize) {
        let (mut off, mut count) = (0_f32, 0);
        arc.quads(0.01, |quad| {
            count += 1;
            for part in 0..=8 {
                off = off.max(((quad.place(part as f32 / 8.) - center).length() - radius).abs());
            }
        });
        (off, count)
    }

    #[test]
    fn arcs_follow_their_circle() {
        let arc = Arc { from: at(10., 0.), radii: at(10., 10.), tilt: 0., large: false, clockwise: true, to: at(0., 10.) };
        let near = farthest(arc, at(0., 0.), 10.);
        assert!(near.0 < 0.02 && near.1 > 1, "{near:?}");
        let far = farthest(Arc { clockwise: false, ..arc }, at(10., 10.), 10.);
        assert!(far.0 < 0.02, "{far:?}");
        let long = farthest(Arc { large: true, ..arc }, at(10., 10.), 10.);
        assert!(long.0 < 0.02 && long.1 > near.1, "{long:?}");
        let half = Arc { radii: at(1., 1.), to: at(-10., 0.), ..arc };
        assert!(farthest(half, at(0., 0.), 10.).0 < 0.02);
    }
}
