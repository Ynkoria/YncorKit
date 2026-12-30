use super::random::Random;
use super::{Pen, Stage, Tones, Visual};
use yncorkit_audio::Sound;

const FLOOR: f32 = 5.6;
const ROOM: f32 = 4.6;

#[derive(Default)]
pub struct City {
    built: Option<(u32, u32, u32)>,
    houses: Vec<House>,
}

struct House {
    x: f32,
    width: f32,
    columns: usize,
    floors: usize,
    windows: Vec<Light>,
    has_mast: bool,
}

struct Light {
    needs: f32,
    glow: f32,
}

impl City {
    fn build(&mut self, stage: &Stage) {
        let wanted = (stage.width as u32, stage.height as u32, stage.variant);
        if self.built == Some(wanted) {
            return;
        }
        self.built = Some(wanted);
        self.houses.clear();
        let mut random = Random::new(21);
        let most = (((stage.height - 8.) / FLOOR) as usize).max(2);
        let mut x = 2.;
        while x < stage.width - 10. {
            let columns = 2 + (random.next() * 2.6) as usize;
            let floors = match stage.variant {
                1 => most.saturating_sub(1) + (random.next() * 1.8) as usize,
                2 => 2 + (random.next() * 2.2) as usize,
                _ => 3 + (random.next() * (most as f32 - 2.)) as usize,
            };
            let floors = floors.clamp(1, most);
            let windows = (0..columns * floors).map(|at| Light {
                needs: ((at / columns) as f32 + random.next() * 1.1) / (floors + 1) as f32,
                glow: 0.,
            });
            let windows = windows.collect();
            let width = columns as f32 * ROOM + 3.4;
            let has_mast = random.next() > 0.78 && floors > 3 && floors < most;
            self.houses.push(House { x, width, columns, floors, windows, has_mast });
            x += width + 1.6;
        }
    }
}

impl Visual for City {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        self.build(stage);
        for house in &mut self.houses {
            let level = (sound.band(house.x / stage.width) * 1.12).min(1.);
            for light in &mut house.windows {
                let wanted = if level > light.needs + 0.05 {
                    1.
                } else if level < light.needs - 0.05 {
                    0.
                } else {
                    light.glow.round()
                };
                let time = match (stage.is_calm, wanted > 0.5) {
                    (true, _) => 0.6,
                    (_, true) => 0.07,
                    _ => 0.28,
                };
                light.glow += (wanted - light.glow) * (1. - (-stage.passed / time).exp());
            }
        }
    }

    fn paint(&self, _: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let height = stage.height;
        let (top_wall, wall) = (tones.0[2].toward(0x1a1824, 0.72), tones.0[2].toward(0x121018, 0.86));
        for house in &self.houses {
            let tall = house.floors as f32 * FLOOR + 3.5;
            let y = height - tall;
            pen.fading([house.x, y, house.width, tall + 3.], 1.4, top_wall, wall);
            if house.has_mast {
                pen.rect([house.x + house.width / 2. - 0.5, y - 4., 1., 4.], 0., top_wall);
            }
            let ink = tones.at((house.x / stage.width * 0.75).min(1.));
            for (at, light) in house.windows.iter().enumerate() {
                let x = house.x + 2.2 + (at % house.columns) as f32 * ROOM;
                let y = height - 5.4 - (at / house.columns) as f32 * FLOOR;
                pen.rect([x, y, 2.9, 3.4], 0.6, ink.clear(0.1 + 0.9 * light.glow));
            }
        }
    }
}
