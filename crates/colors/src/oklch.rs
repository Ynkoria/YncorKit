use super::Color;

const STEPS: usize = 14;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Oklch {
    pub light: f32,
    pub chroma: f32,
    pub hue: f32,
}

impl From<Color> for Oklch {
    fn from(color: Color) -> Self {
        let [red, green, blue] = [color.red, color.green, color.blue].map(to_linear);
        let long = (0.41222146 * red + 0.53633255 * green + 0.051445995 * blue).cbrt();
        let medium = (0.2119035 * red + 0.6806995 * green + 0.10739696 * blue).cbrt();
        let short = (0.08830246 * red + 0.28171885 * green + 0.6299787 * blue).cbrt();
        let light = 0.21045426 * long + 0.7936178 * medium - 0.004072047 * short;
        let a = 1.9779985 * long - 2.4285922 * medium + 0.4505937 * short;
        let b = 0.025904037 * long + 0.78277177 * medium - 0.80867577 * short;
        Self {
            light,
            chroma: a.hypot(b),
            hue: b.atan2(a).to_degrees().rem_euclid(360.),
        }
    }
}

impl From<Oklch> for Color {
    fn from(wanted: Oklch) -> Self {
        if let Some(color) = visible(wanted) {
            return color;
        }
        let (mut low, mut high) = (0., wanted.chroma);
        let mut best = visible(Oklch { chroma: 0., ..wanted });
        for _ in 0..STEPS {
            let chroma = (low + high) / 2.;
            match visible(Oklch { chroma, ..wanted }) {
                Some(color) => {
                    best = Some(color);
                    low = chroma;
                }
                None => high = chroma,
            }
        }
        best.unwrap_or(if wanted.light > 0.5 { Self::from(0xffffff) } else { Self::from(0) })
    }
}

pub fn to_linear(part: u8) -> f32 {
    let part = f32::from(part) / 255.;
    if part <= 0.04045 { part / 12.92 } else { ((part + 0.055) / 1.055).powf(2.4) }
}

fn visible(Oklch { light, chroma, hue }: Oklch) -> Option<Color> {
    const ROOM: f32 = 0.0015;
    let (a, b) = (chroma * hue.to_radians().cos(), chroma * hue.to_radians().sin());
    let long = (light + 0.39633778 * a + 0.21580376 * b).powi(3);
    let medium = (light - 0.105561346 * a - 0.06385417 * b).powi(3);
    let short = (light - 0.08948418 * a - 1.2914855 * b).powi(3);
    let parts = [
        4.0767417 * long - 3.3077116 * medium + 0.23096994 * short,
        -1.268438 * long + 2.6097574 * medium - 0.34131938 * short,
        -0.0041960863 * long - 0.7034186 * medium + 1.7076147 * short,
    ];
    if parts.iter().any(|part| !(-ROOM..=1. + ROOM).contains(part)) {
        return None;
    }
    let [red, green, blue] = parts.map(|part| {
        let part = part.clamp(0., 1.);
        let part =
            if part <= 0.0031308 { part * 12.92 } else { 1.055 * part.powf(1. / 2.4) - 0.055 };
        (part * 255.).round() as u8
    });
    Some(Color::new(red, green, blue))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_color_survives_the_change() {
        for number in (0..0x1000000).step_by(4099) {
            let color = Color::from(number);
            assert_eq!(Color::from(Oklch::from(color)), color);
        }
    }

    #[test]
    fn colors_the_screen_cannot_show_lose_only_their_strength() {
        let color = Color::from(Oklch { light: 0.6, chroma: 0.4, hue: 200. });
        let shown = Oklch::from(color);
        assert!((shown.light - 0.6).abs() < 0.02 && (shown.hue - 200.).abs() < 4.);
        assert_eq!(Color::from(Oklch { light: 1., chroma: 0.3, hue: 20. }), Color::from(0xffffff));
    }
}
