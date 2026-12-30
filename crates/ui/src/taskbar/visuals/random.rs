#[derive(Clone, Debug)]
pub struct Random(u32);

impl Random {
    pub fn new(seed: u32) -> Self {
        Self(seed)
    }

    pub fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let mut value = (self.0 ^ self.0 >> 15).wrapping_mul(1 | self.0);
        value = value.wrapping_add((value ^ value >> 7).wrapping_mul(61 | value)) ^ value;
        (value ^ value >> 14) as f32 / u32::MAX as f32
    }
}

impl Default for Random {
    fn default() -> Self {
        Self::new(5)
    }
}
