use super::visuals::{COVER_SIDE, Cover};
use crate::style::mix;
use image::RgbaImage;

const SIDE: u32 = 20;
const APART: u32 = 90;
const LEAST_LIGHT: u32 = 110;

pub struct Sleeve {
    pub colors: [u32; 3],
    pub mosaic: Cover,
}

pub fn sleeve_of(picture: &[u8]) -> Option<Sleeve> {
    let small = image::decode(picture)?.resized(SIDE, SIDE)?;
    let side = COVER_SIDE as u32;
    let tiles = small.resized(side, side)?;
    let mut mosaic = [0; COVER_SIDE * COVER_SIDE];
    for (tile, pixel) in mosaic.iter_mut().zip(tiles.pixels()) {
        let [red, green, blue, _] = pixel.map(u32::from);
        *tile = red << 16 | green << 8 | blue;
    }
    Some(Sleeve { colors: colors_of(&small)?, mosaic })
}

fn colors_of(small: &RgbaImage) -> Option<[u32; 3]> {
    let mut colors: Vec<(u32, u32)> = small
        .pixels()
        .map(|pixel| {
            let [red, green, blue, _] = pixel.map(u32::from);
            let (most, least) = (red.max(green).max(blue), red.min(green).min(blue));
            let strength = (most - least) * 2 + most.min(200);
            (strength, red << 16 | green << 8 | blue)
        })
        .collect();
    colors.sort_unstable_by_key(|(strength, _)| std::cmp::Reverse(*strength));
    let first = colors.first()?.1;
    let mut chosen = vec![first];
    for (_, color) in colors {
        if chosen.len() < 3 && chosen.iter().all(|known| apart(*known, color) > APART) {
            chosen.push(color);
        }
    }
    let second = chosen.get(1).copied().unwrap_or_else(|| mix(first, 0xffffff, 0.35));
    let third = chosen.get(2).copied().unwrap_or_else(|| mix(first, second, 0.5));
    Some([first, second, third].map(bright))
}

fn apart(first: u32, second: u32) -> u32 {
    [16, 8, 0].map(|shift| (first >> shift & 0xff).abs_diff(second >> shift & 0xff)).iter().sum()
}

pub fn bright(color: u32) -> u32 {
    let most = [16, 8, 0].map(|shift| color >> shift & 0xff).into_iter().max().unwrap_or_default();
    if most >= LEAST_LIGHT {
        return mix(color, 0xffffff, 0.12);
    }
    mix(color, 0xffffff, (LEAST_LIGHT - most) as f32 / 160.)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cover_gives_its_own_colors() {
        let row = [[30, 40, 230].repeat(30), [220, 60, 20].repeat(30)].concat();
        let bytes = image::encode(60, 60, &row.repeat(60)).unwrap_or_default();
        let sleeve = sleeve_of(&bytes);
        let colors = sleeve.as_ref().map_or([0; 3], |sleeve| sleeve.colors);
        let corners = sleeve.map_or([0; 2], |sleeve| [sleeve.mosaic[0], sleeve.mosaic[63]]);
        assert!(corners[0] >> 16 > 200 && corners[1] & 0xff > 200, "{corners:06x?}");
        let has = |shift: u32| colors.iter().any(|color| color >> shift & 0xff > 200);
        assert!(has(16) && has(0), "{colors:06x?}");
        assert!(sleeve_of(b"nothing").is_none());
        assert!(bright(0x000000) > 0x606060);
    }
}
