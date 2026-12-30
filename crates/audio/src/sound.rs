pub const BANDS: usize = 48;
pub const NOTES: usize = 48;

const BASS: usize = 13;
const MIDDLE: usize = 31;
const QUIET: f32 = 0.004;

#[derive(Clone, Debug)]
pub struct Sound {
    pub bands: [f32; BANDS],
    pub notes: [f32; NOTES],
    pub bass: f32,
    pub middle: f32,
    pub treble: f32,
    pub power: f32,
    pub left: f32,
    pub right: f32,
    pub loudness: f32,
    pub beat: f32,
    pub hit: f32,
    pub time: f32,
    pub place: Option<f32>,
}

impl Default for Sound {
    fn default() -> Self {
        Self {
            bands: [0.; BANDS],
            notes: [0.; NOTES],
            bass: 0.,
            middle: 0.,
            treble: 0.,
            power: 0.,
            left: 0.,
            right: 0.,
            loudness: 0.,
            beat: 0.,
            hit: 0.,
            time: 0.,
            place: None,
        }
    }
}

impl Sound {
    pub fn band(&self, at: f32) -> f32 {
        let place = at.clamp(0., 1.) * (BANDS - 1) as f32;
        let first = place as usize;
        let next = (first + 1).min(BANDS - 1);
        self.bands[first] + (self.bands[next] - self.bands[first]) * (place - first as f32)
    }

    pub fn is_quiet(&self) -> bool {
        self.beat < QUIET
            && self.left.max(self.right) < QUIET
            && self.bands.iter().chain(&self.notes).all(|level| *level < QUIET)
    }

    pub(crate) fn sum_up(&mut self) {
        let average = |bands: &[f32]| bands.iter().sum::<f32>() / bands.len() as f32;
        self.bass = average(&self.bands[..BASS]);
        self.middle = average(&self.bands[BASS..MIDDLE]);
        self.treble = average(&self.bands[MIDDLE..]);
        self.power = (self.bass + self.middle + self.treble) / 3.;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_between_two_bands_is_mixed() {
        let mut sound = Sound::default();
        sound.bands[BANDS - 1] = 1.;
        assert_eq!((sound.band(1.), sound.band(2.), sound.band(0.)), (1., 1., 0.));
        let between = sound.band(1. - 0.5 / (BANDS - 1) as f32);
        assert!((between - 0.5).abs() < 0.01);
    }

    #[test]
    fn silence_is_noticed() {
        let mut sound = Sound::default();
        assert!(sound.is_quiet());
        sound.beat = 0.5;
        assert!(!sound.is_quiet());
    }
}
