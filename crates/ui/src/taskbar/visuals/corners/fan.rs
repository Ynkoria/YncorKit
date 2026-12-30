use super::tools::{QUARTER, on};
use super::{Figure, Spot};
use crate::taskbar::visuals::kit::{near, unit};
use crate::taskbar::visuals::{Ink, Pen, Tones};
use yncorkit_audio::Sound;

const BLADES: usize = 12;
const LAST: f32 = (BLADES - 1) as f32;
const FEATHERS: u32 = 1;
const WOOD: u32 = 0x784e38;

#[derive(Debug)]
pub struct Fan {
    levels: [f32; BLADES],
    open: f32,
    time: f32,
}

impl Default for Fan {
    fn default() -> Self {
        Self { levels: [0.; BLADES], open: 0., time: 0. }
    }
}

impl Fan {
    fn way(&self, blade: usize) -> f32 {
        let spread = (QUARTER - 0.1) * self.open;
        let sway = (self.time * 1.4 + blade as f32 * 0.5).sin() * 0.008;
        QUARTER / 2. - spread / 2. + spread * blade as f32 / LAST + sway
    }

    fn reach(&self, blade: usize) -> f32 {
        132. + 94. * self.levels[blade]
    }

    fn paint_cloth(&self, tones: &Tones, pen: &mut Pen) {
        let band = |pen: &mut Pen, [from, to]: [f32; 2], [low, high]: [[f32; 2]; 2], ink: Ink| {
            pen.shape(&[on(low[0], from), on(high[0], from), on(high[1], to), on(low[1], to)], ink);
        };
        for blade in 0..BLADES - 1 {
            let (from, to) = (self.way(blade), self.way(blade + 1));
            let (first, last) = (self.reach(blade), self.reach(blade + 1));
            let (middle, dip) = (from.midpoint(to), first.midpoint(last) - 9.);
            let ink = tones.at(blade as f32 / (BLADES - 2) as f32);
            for (ways, [near, far], dark) in [([from, middle], [first, dip], 0.), ([middle, to], [dip, last], 0.2)] {
                band(pen, ways, [[56., 56.], [near, far]], ink.dark(dark));
                band(pen, ways, [[near - 13., far - 13.], [near - 7., far - 7.]], ink.light(0.5 - dark * 0.5).clear(0.85));
                band(pen, ways, [[84., 84.], [98., 98.]], ink.dark(0.45 + dark * 0.5).clear(0.5));
            }
        }
        for blade in 0..BLADES {
            let way = self.way(blade);
            pen.stick(on(8., way), on(self.reach(blade) - 3., way), 2.6, tones.0[2].dark(0.45));
        }
    }

    fn paint_feathers(&self, tones: &Tones, pen: &mut Pen) {
        let [light, middle, deep] = tones.0;
        for first in [1, 0] {
            for blade in (first..BLADES).step_by(2) {
                let (way, level) = (self.way(blade), self.levels[blade]);
                let far = self.reach(blade) - 14. - if first == 1 { 0. } else { 22. };
                let (tip, ink) = (on(far, way), tones.at(blade as f32 / LAST));
                pen.stick([0., 0.], tip, 2., ink.dark(0.35));
                for barb in 0..9 {
                    let foot = on(far * (0.34 + barb as f32 * 0.065), way);
                    for side in [-0.62, 0.62] {
                        let [across, down] = on(9. + barb as f32, way + side);
                        pen.stick(foot, [foot[0] + across, foot[1] + down], 1.2, ink.clear(0.75));
                    }
                }
                let size = 0.62 + 0.5 * level;
                pen.moved(tip, way, [size, size], |pen| {
                    let eyes = [
                        (ink, [25., 17.]),
                        (deep.dark(0.35), [18., 12.5]),
                        (middle, [12.5, 9.]),
                        (deep.dark(0.6), [7.5, 6.]),
                    ];
                    for (ink, radii) in eyes {
                        pen.oval([-(25. - radii[0]) * 0.35, 0.], radii, 0., ink);
                    }
                    pen.dot(-3., -2.5, 2.6, light.light(0.4));
                });
            }
        }
    }

    fn paint_wood(&self, tones: &Tones, pen: &mut Pen) {
        for blade in 0..BLADES {
            let (way, far) = (self.way(blade), self.reach(blade));
            let ink = tones.at(blade as f32 / LAST).toward(WOOD, 0.22);
            let at = |along: f32, side: f32| {
                let [x, y] = on(along, way);
                [x - way.sin() * side, y + way.cos() * side]
            };
            let back = [at(12., 3.6), at(far - 6., 10.5), at(far, 4.), at(far, -3.), at(far - 6., -9.5), at(12., -2.6)];
            pen.shape(&back, ink.dark(0.42));
            let face =
                [at(12., 2.), at(far - 7., 8.4), at(far - 2., 3.), at(far - 2., -4.), at(far - 7., -9.5), at(12., -3.)];
            pen.shape(&face, ink.dark((blade % 2) as f32 * 0.14));
            for hole in 0..3 {
                let [x, y] = at(far - 19. - hole as f32 * 17., -0.6);
                pen.dot(x, y, 3.6 - hole as f32 * 0.7, ink.dark(0.55));
            }
        }
    }
}

impl Figure for Fan {
    fn step(&mut self, sound: &Sound, spot: &Spot) {
        self.open = near(self.open, unit(0.2 + sound.power * 1.75), spot.passed, spot.choose(1., 1.4));
        self.time += spot.passed;
        for (blade, level) in self.levels.iter_mut().enumerate() {
            *level = near(*level, sound.band(blade as f32 / BLADES as f32 * 0.92), spot.passed, 0.3);
        }
    }

    fn paint(&self, sound: &Sound, spot: &Spot, tones: &Tones, pen: &mut Pen) {
        match spot.variant {
            0 => self.paint_cloth(tones, pen),
            FEATHERS => self.paint_feathers(tones, pen),
            _ => self.paint_wood(tones, pen),
        }
        let [light, middle, deep] = tones.0;
        pen.dot(0., 0., 24., deep.dark(0.4));
        pen.dot(0., 0., 18., middle);
        pen.dot(3., 3., 8. + sound.bass * 3., light);
    }
}
