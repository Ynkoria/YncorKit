use crate::taskbar::visuals::kit::unit;
use crate::taskbar::visuals::{Ink, Pen, Tones};
use yncorkit_audio::Sound;

const LONG: f32 = 46.;

pub struct Carriage {
    pub place: usize,
    pub left: f32,
    pub top: f32,
    pub level: f32,
    pub ink: Ink,
}

pub fn wheel(pen: &mut Pen, [x, rail]: [f32; 2], radius: f32, way: f32, tones: &Tones) {
    let y = rail - radius + 1.6;
    let (sin, cos) = (way / radius).sin_cos();
    let spoke = tones.0[0].dark(0.88);
    pen.dot(x, y, radius, tones.0[0].dark(0.45));
    let (along, up) = (cos * radius, sin * radius);
    pen.line(&[[x - along, y - up], [x + along, y + up]], 1., spoke, spoke);
}

pub fn freight(pen: &mut Pen, carriage: &Carriage, tones: &Tones) {
    let Carriage { place, left, top, level, ink } = *carriage;
    let iron = tones.0[2];
    pen.rect([left + 1., top + 17., LONG - 5., 4.], 0., iron.dark(0.5));
    match place % 3 {
        0 => {
            let tall = 14. * (0.35 + 0.65 * level);
            pen.rect([left + 3., top + 17. - tall, LONG - 9., tall + 1.], 1.5, ink);
            for line in 1..6 {
                let x = left + 3. + line as f32 * (LONG - 9.) / 6.;
                pen.rect([x, top + 18. - tall, 0.9, tall - 1.], 0., iron.dark(0.55));
            }
        }
        1 => {
            pen.rect([left + 3., top + 4., LONG - 9., 14.], 7., ink);
            let long = (LONG - 19.) * unit(level * 1.2 + 0.06);
            pen.rect([left + 8., top + 7., long, 2.4], 1.2, tones.at(0.2).clear(0.25 + 0.75 * level));
        }
        _ => {
            let mut load = vec![[left + 4., top + 11.]];
            for lump in 0..5 {
                let rise = [0., 7., 10., 7., 0.][lump];
                load.push([left + 4. + lump as f32 * (LONG - 11.) / 4., top + 9. - level * rise]);
            }
            load.push([left + LONG - 7., top + 11.]);
            pen.shape(&load, tones.at(0.12).clear(0.35 + 0.65 * level));
            let tub = [
                [left + 2., top + 9.],
                [left + LONG - 5., top + 9.],
                [left + LONG - 9., top + 18.],
                [left + 6., top + 18.],
            ];
            pen.shape(&tub, ink);
        }
    }
}

pub fn car(pen: &mut Pen, carriage: &Carriage, sound: &Sound, width: f32, tones: &Tones, is_old: bool) {
    let Carriage { place, left, top, ink, .. } = *carriage;
    let light = tones.0[0];
    pen.rect([left + 1., top, LONG - 4., 22.], if is_old { 2. } else { 5. }, ink);
    pen.rect([left + 3., top + 15.5, LONG - 8., 1.3], 0., ink.light(0.22));
    if is_old {
        pen.rect([left - 0.5, top - 1.4, LONG - 1., 2.4], 0., ink.dark(0.35));
    }
    for window in 0..4 {
        let away = window as f32 * 9.4;
        let level = sound.band(unit((left + 6. + away) / width) * 0.95);
        let x = left + 5. + away;
        if level > 0.12 {
            pen.rect([x - 1.6, top + 2.6, 10., 12.], 3., light.clear(0.16 * level));
        }
        let glass = light.dark(0.78).mix(light.light(0.35), unit(level * 1.35));
        pen.rect([x, top + 4.4, 6.8, 8.4], 1.6, glass);
        if (place * 4 + window) % 3 == 1 {
            let (shade, up) = (tones.0[2].dark(0.72), level * 1.4);
            pen.dot(x + 3.4, top + 9.3 - up, 1.7, shade);
            pen.rect([x + 1.3, top + 10.9 - up, 4.2, 1.9 + up], 0., shade);
        }
    }
}
