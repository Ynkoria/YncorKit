use gpui::Hsla;

const DARK: u32 = 0x19161c;
pub const WHITE: Ink = Ink { color: [1.; 3], alpha: 1. };
pub const BLACK: Ink = Ink { color: [0.; 3], alpha: 1. };

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ink {
    pub color: [f32; 3],
    pub alpha: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tones(pub [Ink; 3]);

impl From<u32> for Ink {
    fn from(color: u32) -> Self {
        let channel = |shift: u32| (color >> shift & 0xff) as f32 / 255.;
        Self { color: [channel(16), channel(8), channel(0)], alpha: 1. }
    }
}

impl From<Ink> for Hsla {
    fn from(ink: Ink) -> Self {
        let [r, g, b] = ink.color;
        gpui::Rgba { r, g, b, a: ink.alpha.clamp(0., 1.) }.into()
    }
}

impl Ink {
    pub fn clear(self, alpha: f32) -> Self {
        Self { alpha, ..self }
    }

    pub fn mix(self, other: Self, part: f32) -> Self {
        let channel = |place: usize| self.color[place] + (other.color[place] - self.color[place]) * part;
        Self { color: [channel(0), channel(1), channel(2)], alpha: self.alpha + (other.alpha - self.alpha) * part }
    }

    pub fn toward(self, color: u32, part: f32) -> Self {
        self.mix(Self::from(color).clear(self.alpha), part)
    }

    pub fn dark(self, part: f32) -> Self {
        self.toward(DARK, part)
    }

    pub fn light(self, part: f32) -> Self {
        self.toward(0xffffff, part)
    }

    pub fn number(self) -> u32 {
        let channel = |place: usize| (self.color[place].clamp(0., 1.) * 255.).round() as u32;
        channel(0) << 16 | channel(1) << 8 | channel(2)
    }
}

impl Tones {
    pub fn new(colors: [u32; 3]) -> Self {
        Self(colors.map(Ink::from))
    }

    pub fn turned(&self, turn: f32) -> Self {
        let place = turn.rem_euclid(1.) * 3.;
        let (from, part) = (place as usize, place.fract());
        let of = |color: usize| self.0[(from + color) % 3].mix(self.0[(from + color + 1) % 3], part);
        Self([of(0), of(1), of(2)])
    }

    pub fn at(&self, part: f32) -> Ink {
        let part = part.clamp(0., 1.);
        if part < 0.5 {
            self.0[0].mix(self.0[1], part * 2.)
        } else {
            self.0[1].mix(self.0[2], part * 2. - 1.)
        }
    }

    pub fn mix(&self, other: &Self, part: f32) -> Self {
        Self(std::array::from_fn(|place| self.0[place].mix(other.0[place], part)))
    }
}
