use crate::Path;

const CUTS: usize = 16;
const CLOSE: f32 = 0.025;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FillRule {
    EvenOdd,
    #[default]
    NonZero,
}

#[derive(Clone, Copy, Default)]
struct Crossing {
    x: f32,
    turn: i32,
}

struct Edge {
    first: usize,
    end: usize,
    x: f32,
    slope: f32,
    turn: i32,
}

pub fn coverage(path: &Path, rule: FillRule, width: usize, height: usize) -> Vec<f32> {
    let mut covered = vec![0.; width * height];
    let edges = edges(path, height);
    let mut starts = vec![0; height * CUTS + 1];
    edges.iter().for_each(|edge| starts[edge.first..edge.end].iter_mut().for_each(|count| *count += 1));
    let mut total = 0;
    for start in &mut starts {
        total += std::mem::replace(start, total);
    }
    let mut crossings = vec![Crossing::default(); total];
    let mut next = starts.clone();
    for edge in &edges {
        for (step, place) in next[edge.first..edge.end].iter_mut().enumerate() {
            crossings[*place] = Crossing { x: edge.x + step as f32 * edge.slope, turn: edge.turn };
            *place += 1;
        }
    }
    for (cut, ends) in starts.windows(2).enumerate() {
        let line = &mut crossings[ends[0]..ends[1]];
        line.sort_unstable_by(|first, second| first.x.total_cmp(&second.x));
        let row = cut / CUTS * width;
        let mut turns = 0;
        for ends in line.windows(2) {
            turns += ends[0].turn;
            let inside = match rule {
                FillRule::EvenOdd => turns % 2 != 0,
                FillRule::NonZero => turns != 0,
            };
            if inside {
                add(&mut covered[row..row + width], ends[0].x, ends[1].x);
            }
        }
    }
    covered
}

fn edges(path: &Path, height: usize) -> Vec<Edge> {
    let cuts = CUTS as f32;
    let mut found = Vec::new();
    path.lines(CLOSE, |from, to| {
        let (top, bottom, turn) = if from.y < to.y { (from, to, 1) } else { (to, from, -1) };
        let first = (top.y * cuts - 0.5).ceil().max(0.);
        let end = (bottom.y * cuts - 0.5).ceil().min((height * CUTS) as f32);
        if first < end {
            let slope = (bottom.x - top.x) / (bottom.y - top.y);
            let x = top.x + ((first + 0.5) / cuts - top.y) * slope;
            found.push(Edge { first: first as usize, end: end as usize, x, slope: slope / cuts, turn });
        }
    });
    found
}

fn add(row: &mut [f32], from: f32, to: f32) {
    let share = 1. / CUTS as f32;
    let (from, to) = (from.max(0.), to.min(row.len() as f32));
    if from >= to {
        return;
    }
    let (first, last) = (from as usize, to as usize);
    if first == last {
        row[first] += (to - from) * share;
        return;
    }
    row[first] += (first as f32 + 1. - from) * share;
    row[first + 1..last].iter_mut().for_each(|pixel| *pixel += share);
    if let Some(pixel) = row.get_mut(last) {
        *pixel += (to - last as f32) * share;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::at;

    fn square(path: &mut Path, from: f32, to: f32) {
        path.move_to(at(from, from));
        path.line_to(at(to, from));
        path.line_to(at(to, to));
        path.line_to(at(from, to));
        path.close();
    }

    #[test]
    fn edges_are_partly_covered() {
        let mut path = Path::default();
        square(&mut path, 0.5, 3.);
        let found = coverage(&path, FillRule::NonZero, 4, 4);
        assert_eq!(found[..4], [0.25, 0.5, 0.5, 0.]);
        assert_eq!(found[4..8], [0.5, 1., 1., 0.]);
        assert!(found[12..].iter().all(|part| *part == 0.));
    }

    #[test]
    fn rules_differ_in_the_middle() {
        let mut path = Path::default();
        square(&mut path, -2., 9.);
        square(&mut path, 1., 3.);
        assert_eq!(coverage(&path, FillRule::NonZero, 4, 4)[5], 1.);
        assert_eq!(coverage(&path, FillRule::EvenOdd, 4, 4)[5], 0.);
        assert_eq!(coverage(&path, FillRule::EvenOdd, 4, 4)[0], 1.);
    }
}
