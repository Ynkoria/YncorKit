use super::{Area, Edge};
use crate::Result;
use crate::screen::copy_screen;

const AWAY: i32 = 6;
const LINES: usize = 4;
const NEAR: u32 = 14;
const SHORTEST: usize = 24;
const LOOSE: usize = 48;
const LEAST_SHARE: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Region {
    pub from: i32,
    pub to: i32,
    pub color: u32,
}

#[derive(Clone, Copy, Debug)]
struct Run {
    from: usize,
    to: usize,
    color: u32,
}

pub fn regions(shelf: Area, edge: Edge) -> Result<Vec<Region>> {
    let top = match edge {
        Edge::Bottom => shelf.top - AWAY,
        Edge::Top => shelf.bottom() + AWAY - LINES as i32,
    };
    let line = Area { top, height: LINES as i32, ..shelf };
    let picture = copy_screen(line.rect(), None)?;
    Ok(split(&columns(&picture.pixels, shelf.width.max(0) as usize)))
}

fn columns(pixels: &[u8], width: usize) -> Vec<u32> {
    let row = width * 4;
    if row == 0 || pixels.len() < row * LINES {
        return Vec::new();
    }
    let middle = |place: usize| {
        let mut values: [u8; LINES] = std::array::from_fn(|line| pixels[line * row + place]);
        values.sort_unstable();
        u32::from(values[LINES / 2])
    };
    (0..width).map(|x| middle(x * 4 + 2) << 16 | middle(x * 4 + 1) << 8 | middle(x * 4)).collect()
}

pub fn tones_of(regions: &[Region], count: usize) -> Vec<u32> {
    let width = regions.last().map_or(0, |region| region.to);
    let at = |cell: usize| (cell as i32 * 2 + 1) * width / (count as i32 * 2);
    let color = |place: i32| regions.iter().find(|region| place < region.to).map(|region| region.color);
    (0..count).filter_map(|cell| color(at(cell))).collect()
}

pub fn split(colors: &[u32]) -> Vec<Region> {
    let solid = solid(colors);
    let mut found: Vec<Run> = Vec::new();
    let mut place = 0;
    for (turn, run) in solid.iter().enumerate() {
        let before = turn.checked_sub(1).map(|turn| solid[turn]);
        fill(colors, place, run.from, before, Some(*run), &mut found);
        found.push(*run);
        place = run.to;
    }
    fill(colors, place, colors.len(), solid.last().copied(), None, &mut found);
    joined(found)
}

fn solid(colors: &[u32]) -> Vec<Run> {
    let mut runs = Vec::new();
    let mut from = 0;
    while from < colors.len() {
        let long = colors[from..].iter().take_while(|color| apart(colors[from], **color) <= NEAR).count();
        let to = from + long;
        if long >= SHORTEST {
            runs.push(Run { from, to, color: mean(&colors[from..to]) });
        }
        from = to;
    }
    runs
}

fn fill(
    colors: &[u32],
    from: usize,
    to: usize,
    before: Option<Run>,
    after: Option<Run>,
    found: &mut Vec<Run>,
) {
    if from >= to {
        return;
    }
    let loose = &colors[from..to];
    let is_like = |run: &Run| {
        let like = loose.iter().filter(|color| apart(run.color, **color) <= NEAR * 2).count();
        like * LEAST_SHARE >= loose.len()
    };
    if let Some(run) = [before, after].into_iter().flatten().find(is_like) {
        found.push(Run { from, to, color: run.color });
        return;
    }
    if loose.len() < SHORTEST {
        let middle = match (before, after) {
            (Some(_), Some(_)) => from + loose.len() / 2,
            (Some(_), None) => to,
            _ => from,
        };
        let sides = [(before, from, middle), (after, middle, to)];
        found.extend(sides.into_iter().filter_map(|(run, from, to)| Some(Run { from, to, color: run?.color })));
        if before.is_none() && after.is_none() {
            found.push(Run { from, to, color: mean(loose) });
        }
        return;
    }
    let count = (loose.len() / LOOSE).max(1);
    let edge = |part: usize| from + loose.len() * part / count;
    found.extend((0..count).map(|part| {
        let (from, to) = (edge(part), edge(part + 1));
        Run { from, to, color: mean(&colors[from..to]) }
    }));
}

fn joined(runs: Vec<Run>) -> Vec<Region> {
    let mut regions: Vec<Region> = Vec::new();
    for run in runs.into_iter().filter(|run| run.from < run.to) {
        let (from, to) = (run.from as i32, run.to as i32);
        match regions.last_mut() {
            Some(last) if apart(last.color, run.color) <= NEAR / 2 => {
                if to - from > last.to - last.from {
                    last.color = run.color;
                }
                last.to = to;
            }
            _ => regions.push(Region { from, to, color: run.color }),
        }
    }
    regions
}

fn channels(color: u32) -> [u32; 3] {
    [16, 8, 0].map(|shift| color >> shift & 0xff)
}

fn apart(first: u32, second: u32) -> u32 {
    channels(first).into_iter().zip(channels(second)).map(|(first, second)| first.abs_diff(second)).sum()
}

fn mean(colors: &[u32]) -> u32 {
    let count = colors.len().max(1) as u32;
    let sums = colors.iter().fold([0; 3], |sums, color| {
        let color = channels(*color);
        std::array::from_fn(|side| sums[side] + color[side])
    });
    let [red, green, blue] = sums.map(|sum: u32| (sum + count / 2) / count);
    red << 16 | green << 8 | blue
}

#[cfg(test)]
mod tests {
    use super::*;

    const PANEL: u32 = 0x1f1f1f;
    const PAGE: u32 = 0x191919;

    fn found(colors: &[u32]) -> Vec<(i32, i32, u32)> {
        split(colors).into_iter().map(|region| (region.from, region.to, region.color)).collect()
    }

    #[test]
    fn neighbours_keep_a_sharp_edge() {
        let mut colors = vec![PANEL; 282];
        colors.push(0x3a3a3a);
        colors.extend([PAGE; 246]);
        assert_eq!(found(&colors), [(0, 282, PANEL), (282, 529, PAGE)]);
    }

    #[test]
    fn writing_does_not_break_a_region() {
        let mut colors = vec![PANEL; 400];
        for letter in (120..260).step_by(7) {
            colors[letter..letter + 3].fill(0xe0e0e0);
        }
        assert_eq!(found(&colors), [(0, 400, PANEL)]);
    }

    #[test]
    fn a_picture_becomes_even_blocks() {
        let colors: Vec<u32> = (0..480_u32).map(|x| (x * 97 % 256) << 16 | (x * 31 % 256) << 8 | (x % 256)).collect();
        let regions = split(&colors);
        assert!((1..=10).contains(&regions.len()));
        assert_eq!((regions[0].from, regions[regions.len() - 1].to), (0, 480));
        assert!(regions.windows(2).all(|pair| pair[0].to == pair[1].from));
    }

    #[test]
    fn every_line_is_covered_whole() {
        assert!(split(&[]).is_empty());
        for colors in [vec![1; 5], vec![0xff0000; 30], [vec![0xffffff; 9], vec![0; 40], vec![0xff; 9]].concat()] {
            let regions = split(&colors);
            assert_eq!((regions[0].from, regions[regions.len() - 1].to), (0, colors.len() as i32));
            assert!(regions.windows(2).all(|pair| pair[0].to == pair[1].from));
        }
    }

    #[test]
    fn regions_become_even_tones() {
        let regions = split(&[vec![PANEL; 300], vec![0xffffff; 100]].concat());
        assert_eq!(tones_of(&regions, 4), [PANEL, PANEL, PANEL, 0xffffff]);
        assert!(tones_of(&[], 4).is_empty());
    }

    #[test]
    fn a_thin_line_over_the_edge_is_left_out() {
        let mut pixels = Vec::new();
        for line in 0..LINES {
            let tone = if line == 2 { 0xff } else { 0x20 };
            pixels.extend([tone; 4 * 30]);
        }
        assert_eq!(columns(&pixels, 30), [0x202020; 30]);
        assert!(columns(&pixels, 31).is_empty());
    }
}
