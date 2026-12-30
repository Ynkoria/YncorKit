use std::time::Duration;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RgbaImage {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl RgbaImage {
    pub fn from_raw(width: u32, height: u32, pixels: Vec<u8>) -> Option<Self> {
        let length = (width as usize).checked_mul(height as usize)?.checked_mul(4)?;
        (pixels.len() == length).then_some(Self { width, height, pixels })
    }

    pub fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    pub fn as_raw(&self) -> &Vec<u8> {
        &self.pixels
    }

    pub fn pixels(&self) -> impl Iterator<Item = [u8; 4]> {
        self.pixels.as_chunks().0.iter().copied()
    }

    pub fn swap_red_and_blue(&mut self) {
        for [red, _, blue, _] in self.pixels.as_chunks_mut().0 {
            std::mem::swap(red, blue);
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Delay(Duration);

impl Delay {
    pub fn from_millis(millis: u64) -> Self {
        Self(Duration::from_millis(millis))
    }
}

impl From<Delay> for Duration {
    fn from(delay: Delay) -> Self {
        delay.0
    }
}

#[derive(Clone, Debug)]
pub struct Frame {
    buffer: RgbaImage,
    delay: Delay,
}

impl Frame {
    pub fn new(buffer: RgbaImage) -> Self {
        Self { buffer, delay: Delay::default() }
    }

    pub fn buffer(&self) -> &RgbaImage {
        &self.buffer
    }

    pub fn delay(&self) -> Delay {
        self.delay
    }
}
