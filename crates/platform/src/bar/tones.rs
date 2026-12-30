use super::{Area, Edge};
use crate::Result;
use crate::screen::copy_screen;

const AWAY: i32 = 4;
const LINES: i32 = 2;

pub fn tones(shelf: Area, edge: Edge, count: u32) -> Result<Vec<u32>> {
    let top = match edge {
        Edge::Bottom => shelf.top - AWAY,
        Edge::Top => shelf.bottom() + AWAY - LINES,
    };
    let line = Area { top, height: LINES, ..shelf };
    let small = copy_screen(line.rect(), Some((count as i32, 1)))?;
    let colors = small.pixels.chunks_exact(4).map(|pixel| {
        u32::from(pixel[2]) << 16 | u32::from(pixel[1]) << 8 | u32::from(pixel[0])
    });
    Ok(colors.collect())
}
