use crate::taskbar::visuals::Stage;
use crate::taskbar::visuals::kit::{mix, near, part_of, unit};
use yncorkit_audio::Sound;

pub const NIGHT: u32 = 0x111019;

#[derive(Clone, Copy, Debug)]
pub struct Flow {
    pub time: f32,
    awake: f32,
}

#[derive(Debug, Default)]
pub struct Layout(Option<(u32, u32)>);

impl Default for Flow {
    fn default() -> Self {
        Self { time: 2., awake: 1. }
    }
}

impl Flow {
    pub fn step(&mut self, sound: &Sound, stage: &Stage, speed: f32) -> f32 {
        self.awake = near(self.awake, unit(sound.power * 40.), stage.passed, 0.3);
        if self.awake < 0.02 && sound.power < 0.001 {
            self.awake = 0.;
        }
        let passed = stage.pace() * self.awake;
        self.time += passed * speed;
        passed
    }

    pub fn rest(&self, stage: &Stage) -> f32 {
        stage.passed * (1. - self.awake)
    }
}

impl Layout {
    pub fn changed(&mut self, stage: &Stage) -> bool {
        let now = Some((stage.width.to_bits(), stage.variant));
        std::mem::replace(&mut self.0, now) != now
    }
}

pub fn ease(old: f32, new: f32, stage: &Stage, [up, down]: [f32; 2]) -> f32 {
    let time = if new > old { up } else { down };
    near(old, new, stage.passed, time * stage.choose(1., 1.8))
}

pub fn ease_all(levels: &mut Vec<f32>, count: usize, sound: &Sound, stage: &Stage, times: [f32; 2]) {
    levels.resize(count, 0.);
    for (place, level) in levels.iter_mut().enumerate() {
        *level = ease(*level, sound.band(part_of(place, count)), stage, times);
    }
}

pub fn between(levels: &[f32], part: f32) -> f32 {
    let last = levels.len().saturating_sub(1);
    let at = unit(part) * last as f32;
    let place = at as usize;
    let level = |place: usize| levels.get(place.min(last)).copied().unwrap_or_default();
    mix(level(place), level(place + 1), at - place as f32)
}
