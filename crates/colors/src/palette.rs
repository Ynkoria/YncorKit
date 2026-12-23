use super::oklch::Oklch;
use super::{Color, Rule};

pub const SIZE: usize = 5;

#[derive(Clone, Debug, PartialEq)]
pub struct Palette {
    pub colors: [Color; SIZE],
    pub locked: [bool; SIZE],
    pub rule: Rule,
}

impl Palette {
    pub fn new(base: Color, rule: Rule) -> Self {
        let mut palette = Self { colors: [base; SIZE], locked: [false; SIZE], rule };
        palette.build(base);
        palette
    }

    pub fn build(&mut self, base: Color) {
        let base_color = Oklch::from(base);
        let turns = self.rule.turns();
        for place in 0..SIZE {
            if self.locked[place] {
                continue;
            }
            self.colors[place] = if place == 0 {
                base
            } else {
                let turn = match self.rule {
                    Rule::Analogous => [0., 18., -18., 36., -36.][place],
                    _ => turns[place % turns.len()],
                };
                let round = if turns.len() == 1 { place } else { place / turns.len() };
                Oklch {
                    light: moved(base_color.light, round as f32 * 0.13 + 0.02 * place as f32),
                    chroma: base_color.chroma * (1. - 0.12 * round as f32),
                    hue: base_color.hue + turn,
                }
                .into()
            };
        }
    }

    pub fn shuffle(&mut self, seed: u64) {
        let mut random = Random(seed | 1);
        let locked = self.locked.iter().position(|locked| *locked).map(|place| self.colors[place]);
        let base = locked.unwrap_or_else(|| {
            Oklch {
                light: random.between(0.45, 0.8),
                chroma: random.between(0.07, 0.2),
                hue: random.between(0., 360.),
            }
            .into()
        });
        let previous = self.colors;
        self.build(base);
        for place in 0..SIZE {
            if self.locked[place] {
                self.colors[place] = previous[place];
                continue;
            }
            let color = Oklch::from(self.colors[place]);
            self.colors[place] = Oklch {
                light: (color.light + random.between(-0.12, 0.12)).clamp(0.25, 0.94),
                chroma: color.chroma * random.between(0.7, 1.25),
                hue: color.hue + random.between(-8., 8.),
            }
            .into();
        }
    }

    pub fn hex_text(&self) -> String {
        self.colors.map(Color::hex).join(", ")
    }

    pub fn css_text(&self) -> String {
        let lines = self.colors.iter().enumerate();
        let lines = lines.map(|(place, color)| format!("  --color-{}: {};\n", place + 1, color.hex()));
        format!(":root {{\n{}}}\n", lines.collect::<String>())
    }
}

fn moved(light: f32, way: f32) -> f32 {
    if light > 0.6 { (light - way).max(0.2) } else { (light + way).min(0.95) }
}

struct Random(u64);

impl Random {
    fn between(&mut self, low: f32, high: f32) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        low + (high - low) * ((self.0.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 40) as f32 / (1u64 << 24) as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palettes_hold_five_different_colors() {
        for (rule, _) in Rule::ALL {
            let palette = Palette::new(Color::from(0xe07a5f), rule);
            let mut colors = palette.colors.map(Color::number);
            colors.sort_unstable();
            assert!(colors.windows(2).all(|pair| pair[0] != pair[1]), "{rule:?}");
        }
    }

    #[test]
    fn locked_colors_stay_when_the_rest_changes() {
        let mut palette = Palette::new(Color::from(0x3366cc), Rule::Triadic);
        palette.locked[2] = true;
        let before = palette.clone();
        for seed in 1..50 {
            palette.shuffle(seed * 7919);
            assert_eq!(palette.colors[2], before.colors[2]);
        }
        assert_ne!(palette.colors[0], before.colors[0]);
    }

    #[test]
    fn a_palette_is_written_as_css() {
        let palette = Palette::new(Color::from(0x102030), Rule::Monochrome);
        assert!(palette.css_text().starts_with(":root {\n  --color-1: #102030;\n"));
        assert_eq!(palette.hex_text().split(", ").count(), SIZE);
    }
}
