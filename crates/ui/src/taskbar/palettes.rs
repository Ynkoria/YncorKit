use super::settings::{MusicStyle, Tint};
use super::surface::average;
use super::tints::bright;
use super::visuals::Ink;
use crate::style::{highlight_color, mix};

const SUNSET: [u32; 3] = [0xffc27a, 0xf0688a, 0xa56bd6];

const PALETTES: [(Tint, [u32; 3]); 14] = [
    (Tint::Rose, [0xf7d9cd, 0xe5a79b, 0xb76e79]),
    (Tint::Sea, [0xb9f3ee, 0x4fc3d9, 0x3f7fe0]),
    (Tint::Forest, [0xe6f2a2, 0x7fcf7a, 0x2f9c7c]),
    (Tint::Sunset, SUNSET),
    (Tint::Aurora, [0x9ff5c4, 0x57c8e8, 0x9a7bf0]),
    (Tint::White, [0xffffff, 0xe2e0de, 0xa9a6a4]),
    (Tint::Ember, [0xffe08a, 0xff8a3d, 0xd8412f]),
    (Tint::Ice, [0xf2fbff, 0xa8d8f5, 0x6f9bd8]),
    (Tint::Gold, [0xfff1c4, 0xe8bd5c, 0xa87932]),
    (Tint::Mint, [0xe4fff2, 0x8fe8c4, 0x3fae9a]),
    (Tint::Candy, [0xffd9ec, 0xff8fc0, 0x7fc4ff]),
    (Tint::Violet, [0xe6d8ff, 0xb18cf5, 0x6f4fd0]),
    (Tint::Neon, [0x4dfff0, 0xff4fd8, 0x7a5cff]),
    (Tint::Dusk, [0xf4c9a8, 0x9c7fb8, 0x4f5f9f]),
];

pub fn palette(tint: Tint) -> [u32; 3] {
    PALETTES.iter().find(|(known, _)| *known == tint).map_or(SUNSET, |(_, colors)| *colors)
}

pub fn wanted_tones(style: &MusicStyle, cover: Option<[u32; 3]>, above: &[u32]) -> [u32; 3] {
    let of_theme = || {
        let color = highlight_color();
        [mix(color, 0xffffff, 0.45), color, mix(color, 0x40306a, 0.35)]
    };
    let mut colors = match style.tint {
        Tint::Cover => cover.unwrap_or(SUNSET),
        Tint::Theme => of_theme(),
        Tint::Above if above.is_empty() => of_theme(),
        Tint::Above => {
            let third = above.len().div_ceil(3);
            [0, 1, 2].map(|place| bright(average(above.chunks(third).nth(place).unwrap_or(above))))
        }
        Tint::Own => style.own,
        tint => palette(tint),
    };
    if style.is_reversed {
        colors.reverse();
    }
    colors.map(|color| graded(color, style.vividness, style.brightness))
}

fn graded(color: u32, vividness: u32, brightness: u32) -> u32 {
    if (vividness, brightness) == (100, 100) {
        return color;
    }
    let ink = Ink::from(color);
    let [red, green, blue] = ink.color;
    let gray = red * 0.3 + green * 0.59 + blue * 0.11;
    let (vivid, light) = (vividness as f32 / 100., brightness as f32 / 100.);
    let color = ink.color.map(|channel| (gray + (channel - gray) * vivid).clamp(0., 1.));
    let ink = Ink { color, ..ink };
    let ink = if light < 1. { ink.mix(super::visuals::BLACK, 1. - light) } else { ink.light(light - 1.) };
    ink.number()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_follow_the_settings() {
        assert_eq!(graded(0x336699, 100, 100), 0x336699);
        assert_eq!(graded(0x336699, 100, 0), 0x000000);
        let gray = graded(0x336699, 0, 100);
        assert_eq!(gray >> 16, gray & 0xff);
        let style = MusicStyle { tint: Tint::Own, own: [1, 2, 3], ..MusicStyle::default() };
        assert_eq!(wanted_tones(&style, None, &[]), [1, 2, 3]);
        assert_eq!(wanted_tones(&MusicStyle { is_reversed: true, ..style }, None, &[]), [3, 2, 1]);
    }

    #[test]
    fn every_ready_tint_has_colors() {
        let picked = [Tint::Cover, Tint::Theme, Tint::Above, Tint::Own];
        for tint in Tint::ALL.iter().filter(|tint| !picked.contains(tint)) {
            assert!(PALETTES.iter().any(|(known, _)| known == tint), "{tint:?}");
        }
    }
}
