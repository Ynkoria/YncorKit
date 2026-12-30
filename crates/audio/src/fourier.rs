use std::f32::consts::TAU;

pub struct Fourier {
    order: Vec<u32>,
    shape: Vec<f32>,
    turns: Vec<[f32; 2]>,
    values: Vec<[f32; 2]>,
}

impl Fourier {
    pub fn new(length: usize) -> Self {
        let length = length.next_power_of_two();
        let bits = length.trailing_zeros();
        let turn = |step: usize| TAU * step as f32 / length as f32;
        Self {
            order: (0..length as u32).map(|place| place.reverse_bits() >> (32 - bits)).collect(),
            shape: (0..length).map(|step| 0.5 - 0.5 * turn(step).cos()).collect(),
            turns: (0..length / 2).map(|step| [turn(step).cos(), -turn(step).sin()]).collect(),
            values: vec![[0.; 2]; length],
        }
    }

    pub fn favoring_new(length: usize, fresh: usize) -> Self {
        let mut fourier = Self::new(length);
        let old = fourier.length() - fresh;
        for (step, shape) in fourier.shape.iter_mut().enumerate() {
            let part = if step < old { step as f32 / old as f32 } else { 1. + (step - old) as f32 / fresh as f32 };
            *shape = 0.5 - 0.5 * (part * TAU / 2.).cos();
        }
        fourier
    }

    pub fn length(&self) -> usize {
        self.values.len()
    }

    pub fn read(&mut self, frames: &[[f32; 2]]) {
        let length = self.values.len();
        for (step, frame) in frames.iter().take(length).enumerate() {
            let shape = self.shape[step];
            self.values[self.order[step] as usize] = [frame[0] * shape, frame[1] * shape];
        }
        let mut half = 1;
        while half < length {
            let stride = length / half / 2;
            for group in self.values.chunks_exact_mut(half * 2) {
                let (first, second) = group.split_at_mut(half);
                for (step, (low, high)) in first.iter_mut().zip(second).enumerate() {
                    let [cosine, sine] = self.turns[step * stride];
                    let real = high[0] * cosine - high[1] * sine;
                    let other = high[0] * sine + high[1] * cosine;
                    *high = [low[0] - real, low[1] - other];
                    *low = [low[0] + real, low[1] + other];
                }
            }
            half *= 2;
        }
    }

    pub fn level(&self, at: usize) -> f32 {
        let length = self.values.len();
        let at = at.clamp(1, length / 2 - 1);
        let ([a, b], [c, d]) = (self.values[at], self.values[length - at]);
        let sum = (a + c).powi(2) + (b - d).powi(2) + (b + d).powi(2) + (c - a).powi(2);
        (sum / 2.).sqrt() / length as f32 * 2.
    }

    pub fn level_between(&self, at: f32) -> f32 {
        let first = at as usize;
        let (low, high) = (self.level(first), self.level(first + 1));
        low + (high - low) * at.fract()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pure_tone_is_found_in_its_place() {
        let mut fourier = Fourier::new(1024);
        let tone = |place: f32, step: usize| (TAU * place * step as f32 / 1024.).sin();
        let frames: Vec<_> = (0..1024).map(|step| [tone(40., step), tone(200., step)]).collect();
        fourier.read(&frames);
        let loudest = (1..120).max_by(|a, b| fourier.level(*a).total_cmp(&fourier.level(*b)));
        assert_eq!(loudest, Some(40));
        assert!(fourier.level(200) > 100. * fourier.level(300));
        assert!((fourier.level(40) - fourier.level(200)).abs() < 0.01);
    }
}
