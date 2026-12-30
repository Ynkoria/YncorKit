use yncorkit_video::Result;
use yncorkit_video::writer::Pair;

const HOP: usize = 960;
const SEARCH: i64 = 480;
const STEP: usize = 4;

type Read<'a> = &'a mut dyn FnMut(i64, usize) -> Result<Vec<Pair>>;

pub struct Stretch {
    pace: f64,
    hops: i64,
    previous: i64,
    tail: Vec<Pair>,
}

impl Stretch {
    pub fn new(pace: f64) -> Self {
        Self { pace, hops: 0, previous: 0, tail: Vec::new() }
    }

    pub fn next(&mut self, read: Read) -> Result<Vec<Pair>> {
        let wanted = (self.hops as f64 * HOP as f64 * self.pace) as i64;
        let place = if self.hops == 0 { wanted } else { self.best_place(wanted, read)? };
        let mut sound = read(place, HOP * 2)?;
        let tail = sound.split_off(HOP);
        for (number, (new, old)) in sound.iter_mut().zip(&self.tail).enumerate() {
            let part = number as f32 / HOP as f32;
            for (new, old) in new.iter_mut().zip(old) {
                *new = (f32::from(*new) * part + f32::from(*old) * (1. - part)) as i16;
            }
        }
        self.tail = tail;
        self.previous = place;
        self.hops += 1;
        Ok(sound)
    }

    fn best_place(&self, wanted: i64, read: Read) -> Result<i64> {
        let first = (wanted - SEARCH).max(0);
        let room = read(first, HOP + 2 * SEARCH as usize)?;
        let likeness = |shift: usize| {
            let part = room[shift..shift + HOP].iter().zip(&self.tail).step_by(STEP);
            let (mut same, mut power) = (0f64, 1f64);
            for (new, old) in part {
                let (new, old) = (f64::from(new[0]) + f64::from(new[1]), f64::from(old[0]) + f64::from(old[1]));
                same += new * old;
                power += new * new;
            }
            same / power.sqrt()
        };
        let shifts = (0..2 * SEARCH as usize).step_by(STEP);
        let best = shifts.max_by(|first, second| likeness(*first).total_cmp(&likeness(*second)));
        Ok(first + best.unwrap_or(0) as i64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wave(place: i64) -> Pair {
        let value = (place as f64 * 440. * std::f64::consts::TAU / 48_000.).sin() * 10_000.;
        [value as i16; 2]
    }

    fn crossings(sound: &[Pair]) -> usize {
        sound.windows(2).filter(|pair| pair[0][0] < 0 && pair[1][0] >= 0).count()
    }

    #[test]
    fn speed_keeps_the_pitch() {
        for pace in [0.5, 1.5, 2., 4.] {
            let mut stretch = Stretch::new(pace);
            let mut read =
                |from: i64, count: usize| Ok((from..from + count as i64).map(wave).collect());
            let mut sound = Vec::new();
            for _ in 0..50 {
                sound.extend(stretch.next(&mut read).unwrap_or_default());
            }
            assert_eq!(sound.len(), 48_000);
            let found = crossings(&sound);
            assert!((430..=450).contains(&found), "{pace}: {found}");
        }
    }
}
