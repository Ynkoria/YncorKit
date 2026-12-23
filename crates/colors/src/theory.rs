use super::Color;
use super::oklch::{Oklch, to_linear};

const SHADES: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    Analogous,
    Complementary,
    Split,
    Triadic,
    Square,
    Monochrome,
}

impl Rule {
    pub const ALL: [(Self, &str); 6] = [
        (Self::Analogous, "analogous"),
        (Self::Complementary, "complementary"),
        (Self::Split, "split"),
        (Self::Triadic, "triadic"),
        (Self::Square, "square"),
        (Self::Monochrome, "monochrome"),
    ];

    pub fn turns(self) -> &'static [f32] {
        match self {
            Self::Analogous => &[-30., 0., 30.],
            Self::Complementary => &[0., 180.],
            Self::Split => &[0., 150., 210.],
            Self::Triadic => &[0., 120., 240.],
            Self::Square => &[0., 90., 180., 270.],
            Self::Monochrome => &[0.],
        }
    }

    pub fn colors(self, color: Color) -> Vec<Color> {
        let base = Oklch::from(color);
        let turned = |turn: &f32| match *turn {
            0. => color,
            turn => Oklch { hue: base.hue + turn, ..base }.into(),
        };
        self.turns().iter().map(turned).collect()
    }
}

pub fn shades(color: Color) -> Vec<Color> {
    let base = Oklch::from(color);
    let shade = |step: usize| {
        let light = 0.97 - 0.80 * step as f32 / (SHADES - 1) as f32;
        let distance = (light - base.light).abs();
        Oklch { light, chroma: base.chroma * (1. - 0.6 * distance), ..base }.into()
    };
    (0..SHADES).map(shade).collect()
}

pub fn contrast(first: Color, second: Color) -> f32 {
    let brightness = |color: Color| {
        let [red, green, blue] = [color.red, color.green, color.blue].map(to_linear);
        0.2126 * red + 0.7152 * green + 0.0722 * blue + 0.05
    };
    let (first, second) = (brightness(first), brightness(second));
    first.max(second) / first.min(second)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contrast_matches_the_web_standard() {
        let (white, black) = (Color::from(0xffffff), Color::from(0));
        assert!((contrast(white, black) - 21.).abs() < 0.01);
        assert!((contrast(white, Color::from(0x767676)) - 4.54).abs() < 0.01);
    }

    #[test]
    fn related_colors_keep_the_chosen_color() {
        let color = Color::from(0xe07a5f);
        for (rule, _) in Rule::ALL {
            assert!(rule.colors(color).contains(&color));
        }
    }

    #[test]
    fn shades_run_from_light_to_dark() {
        for color in [0xe07a5f, 0x1040ff, 0x808080, 0] {
            let white = Color::from(0xffffff);
            let steps: Vec<_> =
                shades(Color::from(color)).into_iter().map(|shade| contrast(shade, white)).collect();
            assert!(steps.is_sorted());
        }
    }
}
