use super::{Area, Edge};
use crate::Result;
use crate::screen::copy_screen;

pub const GLOW_CELLS: usize = 24;
const ACROSS: usize = 64;
const DOWN: usize = 36;
const HUES: usize = 12;
const COLORFUL: f32 = 0.05;
const SPREAD: f32 = 0.28;
const CROWD: f32 = 1.3;
const LIVELY: f32 = 1.2;
const BRIGHTEST: f32 = 0.78;
const GRAY: f32 = 0.32;

#[derive(Clone, Copy, Default)]
struct Heap {
    weight: f32,
    color: [f32; 3],
    place: f32,
}

pub fn glow(screen: Area, shelf: Area, edge: Edge) -> Result<Vec<u32>> {
    let height = match edge {
        Edge::Bottom => shelf.top - screen.top,
        Edge::Top => screen.bottom() - shelf.bottom(),
    };
    let top = if edge == Edge::Bottom { screen.top } else { shelf.bottom() };
    let seen = Area { top, height: height.max(1), ..screen };
    let small = copy_screen(seen.rect(), Some((ACROSS as i32, DOWN as i32)))?;
    Ok(glow_of(&small.pixels, ACROSS))
}

pub fn glow_of(pixels: &[u8], width: usize) -> Vec<u32> {
    let mut heaps = [Heap::default(); HUES];
    let (mut chroma_sum, mut light) = (0., 0.);
    let count = (pixels.len() / 4).max(1) as f32;
    for (place, pixel) in pixels.chunks_exact(4).enumerate() {
        let color = [2, 1, 0].map(|side| f32::from(pixel[side]) / 255.);
        let most = color.into_iter().fold(0., f32::max);
        let chroma = most - color.into_iter().fold(1., f32::min);
        chroma_sum += chroma;
        light += color.iter().sum::<f32>() / 3.;
        let heap = &mut heaps[hue_of(color, most, chroma)];
        heap.weight += chroma;
        heap.place += chroma * ((place % width.max(1)) as f32 + 0.5) / width.max(1) as f32;
        for (sum, part) in heap.color.iter_mut().zip(color) {
            *sum += part * chroma;
        }
    }
    let gray = [light / count * GRAY; 3];
    let share = (chroma_sum / count / COLORFUL).min(1.);
    (0..GLOW_CELLS)
        .map(|cell| {
            let color = color_at(&heaps, (cell as f32 + 0.5) / GLOW_CELLS as f32);
            packed(std::array::from_fn(|side| gray[side] + (color[side] - gray[side]) * share))
        })
        .collect()
}

fn hue_of([red, green, blue]: [f32; 3], most: f32, chroma: f32) -> usize {
    if chroma <= 0. {
        return 0;
    }
    let turn = if most == red {
        (green - blue) / chroma
    } else if most == green {
        (blue - red) / chroma + 2.
    } else {
        (red - green) / chroma + 4.
    };
    (turn.rem_euclid(6.) / 6. * HUES as f32) as usize % HUES
}

fn color_at(heaps: &[Heap; HUES], place: f32) -> [f32; 3] {
    let (mut sum, mut whole) = ([0.; 3], 0.);
    for heap in heaps.iter().filter(|heap| heap.weight > 0.) {
        let away = (place - heap.place / heap.weight) / SPREAD;
        let part = heap.weight.powf(CROWD) * (-away * away).exp();
        let color = lively(heap.color.map(|side| side / heap.weight));
        for (sum, side) in sum.iter_mut().zip(color) {
            *sum += side * part;
        }
        whole += part;
    }
    if whole > 0. { sum.map(|side| side / whole) } else { sum }
}

fn lively(color: [f32; 3]) -> [f32; 3] {
    let middle = color.iter().sum::<f32>() / 3.;
    let color = color.map(|side| (middle + (side - middle) * LIVELY).max(0.));
    let most = color.into_iter().fold(0., f32::max);
    let part = if most > BRIGHTEST { BRIGHTEST / most } else { 1. };
    color.map(|side| side * part)
}

fn packed(color: [f32; 3]) -> u32 {
    color.into_iter().fold(0, |color, side| color << 8 | (side.clamp(0., 1.) * 255.).round() as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(color: impl Fn(usize) -> u32) -> Vec<u32> {
        let pixel = |place: usize| {
            let color = color(place % ACROSS);
            [color as u8, (color >> 8) as u8, (color >> 16) as u8, 255]
        };
        glow_of(&(0..ACROSS * DOWN).flat_map(pixel).collect::<Vec<_>>(), ACROSS)
    }

    fn sides(color: u32) -> [i32; 3] {
        [16, 8, 0].map(|shift| (color >> shift & 0xff) as i32)
    }

    #[test]
    fn a_colorful_part_colors_the_whole_glow() {
        let glow = picture(|x| if x < 20 { 0xd02020 } else { 0x202020 });
        assert_eq!(glow.len(), GLOW_CELLS);
        assert!(glow.iter().all(|color| sides(*color)[0] > sides(*color)[2] * 2));
    }

    #[test]
    fn two_colors_meet_without_an_edge() {
        let glow = picture(|x| if x < ACROSS / 2 { 0xd06020 } else { 0x2060d0 });
        let (first, last) = (sides(glow[0]), sides(glow[GLOW_CELLS - 1]));
        assert!(first[0] > first[2] && last[2] > last[0]);
        for pair in glow.windows(2) {
            let steps = sides(pair[0]).into_iter().zip(sides(pair[1])).map(|(from, to)| (from - to).abs());
            assert!(steps.max().unwrap_or_default() < 32);
        }
    }

    #[test]
    fn a_screen_without_color_stays_calm() {
        for (screen, most) in [(0x000000, 0), (0xffffff, 0x60), (0x808080, 0x30)] {
            for color in picture(|_| screen) {
                let [red, green, blue] = sides(color);
                assert!(red == green && green == blue && red <= most);
            }
        }
    }

    #[test]
    fn nothing_seen_gives_a_dark_glow() {
        assert_eq!(glow_of(&[], ACROSS), vec![0; GLOW_CELLS]);
    }
}
