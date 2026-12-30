use crate::taskbar::visuals::kit::{near, unit};
use crate::taskbar::visuals::{Pen, Stage, Tones, Visual};
use yncorkit_audio::Sound;

const WIDE: u32 = 1;
const BANDONEON: u32 = 2;

pub struct Accordion {
    time: f32,
    open: f32,
}

impl Default for Accordion {
    fn default() -> Self {
        Self { time: 0., open: 0.3 }
    }
}

fn buttons(sound: &Sound, tones: &Tones, [x, wide, middle]: [f32; 3], rows: usize, first: usize, pen: &mut Pen) {
    let columns = (wide / 9.) as usize;
    let [dark, bright] = [tones.0[2].dark(0.6), tones.0[0].light(0.4)];
    for button in 0..rows * columns {
        let (row, column) = ((button / columns) as f32, (button % columns) as f32);
        let note = sound.notes[(first + button) % sound.notes.len()];
        let x = x + wide / 2. + (column - (columns as f32 - 1.) / 2.) * 9.;
        let y = middle + (row - (rows as f32 - 1.) / 2.) * 10.;
        pen.dot(x, y, 3., dark.mix(bright, unit(note * 1.3)));
    }
}

impl Visual for Accordion {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        self.time += stage.passed * stage.choose(1.25, 0.6);
        let wanted = 0.28 + 0.62 * sound.power + 0.2 * (self.time * 2.).sin() * sound.power;
        self.open = near(self.open, unit(wanted), stage.passed, stage.choose(0.34, 0.7));
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (width, height) = (stage.width, stage.height);
        let is_wide = stage.variant == WIDE;
        let side = if is_wide { 14. } else { (width * 0.17).min(50.) };
        let most = width - side * 2. - 8.;
        let long = most * unit(self.open + if is_wide { 0.12 } else { 0. });
        let start = (width - long) / 2.;
        let count = ((most / 13.).round() as usize).max(6);
        let each = long / count as f32;
        for fold in 0..count {
            let part = fold as f32 / count as f32;
            let (x, ink) = (start + fold as f32 * each, tones.at(part));
            let top = 5. - sound.band(part) * 3.;
            let (middle, end, low) = (x + each / 2., x + each, height - top);
            pen.shape(&[[x, top + 4.], [middle, top], [middle, low], [x, low - 4.]], ink.dark(0.24));
            pen.shape(&[[middle, top], [end, top + 4.], [end, low - 4.], [middle, low]], ink.dark(0.44));
        }
        for is_right in [false, true] {
            let x = if is_right { start + long } else { start - side };
            let inks = [tones.0[1].light(0.12), tones.0[2].dark(0.35)];
            pen.fading([x, 2., side, height - 4.], 6., inks[0], inks[1]);
            if is_wide {
                continue;
            }
            if is_right || stage.variant == BANDONEON {
                let rows = if stage.variant == BANDONEON { 3 } else { 4 };
                buttons(sound, tones, [x, side, height / 2.], rows, if is_right { 0 } else { 22 }, pen);
                continue;
            }
            for key in 0..7 {
                let level = sound.notes[key * 3].max(sound.notes[key * 3 + 24]);
                let ink = tones.0[0].light(0.75).mix(tones.0[1], unit(level * 1.4));
                pen.rect([x + 5., 5.5 + key as f32 * 5.4, side * 0.58, 4.3], 1., ink);
            }
        }
    }
}
