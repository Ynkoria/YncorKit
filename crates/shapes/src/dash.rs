use crate::{Path, Point, Quad, Step};

const PARTS: usize = 16;
const CLOSE: f32 = 0.05;

struct Pattern<'a> {
    lengths: &'a [f32],
    index: usize,
    left: f32,
    drawing: bool,
}

pub fn dashed(path: &Path, lengths: &[f32]) -> Option<Path> {
    let sound = lengths.iter().all(|length| *length >= 0. && length.is_finite());
    if !sound || lengths.iter().sum::<f32>() <= 0. {
        return None;
    }
    let mut result = Path::default();
    let mut pattern = Pattern { lengths, index: 0, left: lengths[0], drawing: true };
    let (mut start, mut last) = (Point::default(), Point::default());
    for step in path.steps() {
        match *step {
            Step::Move(to) => {
                start = to;
                pattern = Pattern { lengths, index: 0, left: lengths[0], drawing: true };
                result.move_to(to);
            }
            Step::Line(to) => pattern.follow(Quad::line(last, to), true, &mut result),
            Step::Quad(over, to) => pattern.follow(Quad { from: last, over, to }, false, &mut result),
            Step::Cubic(first, second, to) => crate::Cubic { from: last, first, second, to }
                .quads(CLOSE, |quad| pattern.follow(quad, false, &mut result)),
            Step::Close => pattern.follow(Quad::line(last, start), true, &mut result),
        }
        last = match *step {
            Step::Move(to) | Step::Line(to) | Step::Quad(_, to) | Step::Cubic(_, _, to) => to,
            Step::Close => start,
        };
    }
    Some(result)
}

impl Pattern<'_> {
    fn follow(&mut self, curve: Quad, straight: bool, result: &mut Path) {
        let mut ways = [0.; PARTS + 1];
        let mut last = curve.from;
        for part in 1..=PARTS {
            let place = curve.place(part as f32 / PARTS as f32);
            ways[part] = ways[part - 1] + (place - last).length();
            last = place;
        }
        let whole = ways[PARTS];
        let (mut done, mut start) = (0., 0.);
        while whole - done > self.left {
            done += self.left;
            let end = part_at(&ways, done);
            self.draw(curve.between(start, end), straight, result);
            start = end;
            self.index = (self.index + 1) % self.lengths.len();
            self.left = self.lengths[self.index];
            self.drawing = !self.drawing;
            if self.drawing {
                result.move_to(curve.place(start));
            }
        }
        self.left -= whole - done;
        self.draw(curve.between(start, 1.), straight, result);
    }

    fn draw(&self, piece: Quad, straight: bool, result: &mut Path) {
        if self.drawing && straight {
            result.line_to(piece.to);
        } else if self.drawing {
            result.quad_to(piece.over, piece.to);
        }
    }
}

fn part_at(ways: &[f32; PARTS + 1], way: f32) -> f32 {
    let next = ways.partition_point(|known| *known < way).clamp(1, PARTS);
    let (before, after) = (ways[next - 1], ways[next]);
    let extra = if after > before { (way - before) / (after - before) } else { 0. };
    ((next - 1) as f32 + extra) / PARTS as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::at;

    #[test]
    fn a_line_becomes_dashes() {
        let mut path = Path::default();
        path.move_to(at(0., 0.));
        path.line_to(at(10., 0.));
        let steps = dashed(&path, &[3., 2.]).map(|path| path.steps().to_vec()).unwrap_or_default();
        let places: Vec<f32> = steps
            .iter()
            .filter_map(|step| match step {
                Step::Move(to) | Step::Line(to) => Some(to.x.round()),
                _ => None,
            })
            .collect();
        assert_eq!(places, [0., 3., 5., 8.]);
        assert!(dashed(&path, &[0., 0.]).is_none() && dashed(&path, &[-1., 2.]).is_none());
    }
}
