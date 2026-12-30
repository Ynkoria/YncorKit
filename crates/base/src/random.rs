use std::hash::{BuildHasher, Hasher, RandomState};

pub struct Dice(u64);

impl Dice {
    pub fn new(seed: u64) -> Self {
        Self(seed ^ 0x9e37_79b9_7f4a_7c15)
    }

    pub fn roll(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut value = self.0;
        value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        value ^ (value >> 31)
    }

    pub fn chance(&mut self, wanted: u32, of: u32) -> bool {
        ((self.roll() >> 32) * u64::from(of)) >> 32 < u64::from(wanted)
    }
}

pub fn unpredictable() -> u64 {
    RandomState::new().build_hasher().finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chance_follows_the_ratio() {
        let mut dice = Dice::new(0);
        let hits = (0..100_000).filter(|_| dice.chance(60, 90)).count();
        assert!((66_000..67_400).contains(&hits), "{hits}");
        assert!((0..100).all(|_| dice.chance(5, 5)));
    }

    #[test]
    fn every_value_differs() {
        assert_ne!(unpredictable(), unpredictable());
    }
}
