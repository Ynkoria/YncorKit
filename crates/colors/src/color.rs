#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hsv {
    pub hue: f32,
    pub saturation: f32,
    pub value: f32,
}

impl Color {
    pub fn new(red: u8, green: u8, blue: u8) -> Self {
        Self { red, green, blue }
    }

    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim().trim_start_matches('#');
        if !text.bytes().all(|letter| letter.is_ascii_hexdigit()) {
            return None;
        }
        let digits = match text.len() {
            3 => text.chars().flat_map(|digit| [digit, digit]).collect(),
            6 => text.to_owned(),
            _ => return None,
        };
        u32::from_str_radix(&digits, 16).ok().map(Self::from)
    }

    pub fn number(self) -> u32 {
        u32::from_be_bytes([0, self.red, self.green, self.blue])
    }

    pub fn hex(self) -> String {
        format!("#{:06X}", self.number())
    }

    pub fn rgb_text(self) -> String {
        format!("rgb({}, {}, {})", self.red, self.green, self.blue)
    }

    pub fn hsl_text(self) -> String {
        let Hsv { hue, saturation, value } = self.hsv();
        let light = value * (1. - saturation / 2.);
        let room = light.min(1. - light);
        let saturation = if room <= 0. { 0. } else { (value - light) / room };
        let percent = |part: f32| (part * 100.).round();
        format!("hsl({}, {}%, {}%)", hue.round() % 360., percent(saturation), percent(light))
    }

    pub fn hsv(self) -> Hsv {
        let parts = [self.red, self.green, self.blue].map(|part| f32::from(part) / 255.);
        let [red, green, blue] = parts;
        let value = parts.into_iter().fold(0., f32::max);
        let range = value - parts.into_iter().fold(1., f32::min);
        let hue = if range == 0. {
            0.
        } else if value == red {
            ((green - blue) / range).rem_euclid(6.)
        } else if value == green {
            (blue - red) / range + 2.
        } else {
            (red - green) / range + 4.
        };
        Hsv {
            hue: hue * 60.,
            saturation: if value == 0. { 0. } else { range / value },
            value,
        }
    }
}

impl From<u32> for Color {
    fn from(number: u32) -> Self {
        let [_, red, green, blue] = number.to_be_bytes();
        Self { red, green, blue }
    }
}

impl From<Hsv> for Color {
    fn from(hsv: Hsv) -> Self {
        let part = |shift: f32| {
            let place = (shift + hsv.hue / 60.).rem_euclid(6.);
            let strength = place.min(4. - place).clamp(0., 1.);
            ((hsv.value - hsv.value * hsv.saturation * strength) * 255.).round() as u8
        };
        Self::new(part(5.), part(3.), part(1.))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_are_read_and_written() {
        let color = Color::parse("#e07a5f");
        assert_eq!(color, Some(Color::new(224, 122, 95)));
        let texts = color.map(|color| [color.hex(), color.rgb_text(), color.hsl_text()]);
        let expected = ["#E07A5F", "rgb(224, 122, 95)", "hsl(13, 68%, 63%)"].map(str::to_owned);
        assert_eq!(texts, Some(expected));
        assert_eq!(Color::parse("0af"), Some(Color::new(0, 170, 255)));
        assert_eq!(Color::parse("#12"), None);
        assert_eq!(Color::parse("çığ"), None);
    }

    #[test]
    fn every_color_survives_the_change_to_hsv() {
        for number in (0..0x1000000).step_by(997) {
            let color = Color::from(number);
            assert_eq!(Color::from(color.hsv()), color);
        }
    }
}
