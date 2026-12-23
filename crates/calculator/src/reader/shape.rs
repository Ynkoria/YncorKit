use super::Picture;

const VISIBLE: f32 = 0.4;
const OVERLAP: f32 = 0.25;
const MAX_CUTS: usize = 4;
const TALL: f32 = 0.6;
const COLUMNS: usize = 12;
const ROWS: usize = 16;

pub type Grid = [f32; COLUMNS * ROWS];

pub const fn grid_len() -> f32 {
    (COLUMNS * ROWS) as f32
}

#[derive(Clone, Copy, Debug)]
pub struct Shape {
    pub left: usize,
    pub top: usize,
    pub right: usize,
    pub bottom: usize,
    pub pieces: usize,
}

pub struct Line {
    pub shapes: Vec<Shape>,
    pub height: f32,
    pub bottom: f32,
}

impl Shape {
    pub fn find(picture: &Picture) -> Vec<Self> {
        let mut seen = vec![false; picture.width * picture.height];
        let mut shapes = Vec::new();
        for start in 0..seen.len() {
            let (x, y) = (start % picture.width, start / picture.width);
            if !seen[start] && picture.ink(x, y) >= VISIBLE {
                shapes.push(Self::follow(picture, x, y, &mut seen));
            }
        }
        shapes
    }

    pub fn whole(picture: &Picture) -> Option<Self> {
        Self::find(picture).into_iter().reduce(Self::join)
    }

    fn follow(picture: &Picture, x: usize, y: usize, seen: &mut [bool]) -> Self {
        let mut shape = Self { left: x, top: y, right: x + 1, bottom: y + 1, pieces: 1 };
        let mut waiting = vec![(x, y)];
        seen[y * picture.width + x] = true;
        while let Some((x, y)) = waiting.pop() {
            shape = shape.join(Self { left: x, top: y, right: x + 1, bottom: y + 1, pieces: 0 });
            for near_y in y.saturating_sub(1)..(y + 2).min(picture.height) {
                for near_x in x.saturating_sub(1)..(x + 2).min(picture.width) {
                    let place = near_y * picture.width + near_x;
                    if !seen[place] && picture.ink(near_x, near_y) >= VISIBLE {
                        seen[place] = true;
                        waiting.push((near_x, near_y));
                    }
                }
            }
        }
        shape
    }

    fn join(self, other: Self) -> Self {
        Self {
            left: self.left.min(other.left),
            top: self.top.min(other.top),
            right: self.right.max(other.right),
            bottom: self.bottom.max(other.bottom),
            pieces: self.pieces + other.pieces,
        }
    }

    pub fn width(&self) -> f32 {
        (self.right - self.left) as f32
    }

    pub fn height(&self) -> f32 {
        (self.bottom - self.top) as f32
    }

    fn is_beside(&self, other: &Self) -> bool {
        let shared = self.right.min(other.right).saturating_sub(self.left.max(other.left));
        shared as f32 >= self.width().min(other.width()) * OVERLAP
    }

    pub fn split(&self, picture: &Picture) -> Vec<(Self, Self)> {
        let ink = |x| (self.top..self.bottom).map(|y| picture.ink(x, y)).sum::<f32>();
        let mut columns: Vec<_> = (self.left + 2..self.right.saturating_sub(1)).collect();
        columns.sort_by(|one, other| ink(*one).total_cmp(&ink(*other)));
        let halves = columns.into_iter().take(MAX_CUTS).filter_map(|x| {
            let left = Self { right: x, ..*self }.tight(picture)?;
            Some((left, Self { left: x, ..*self }.tight(picture)?))
        });
        halves.collect()
    }

    fn tight(&self, picture: &Picture) -> Option<Self> {
        let rows = self.top..self.bottom;
        let points = rows.flat_map(|y| (self.left..self.right).map(move |x| (x, y)));
        points
            .filter(|(x, y)| picture.ink(*x, *y) >= VISIBLE)
            .map(|(x, y)| Self { left: x, top: y, right: x + 1, bottom: y + 1, pieces: 0 })
            .reduce(Self::join)
            .map(|shape| Self { pieces: 1, ..shape })
    }

    pub fn grid(&self, picture: &Picture) -> Grid {
        let mut grid = [0.; COLUMNS * ROWS];
        let (step_x, step_y) = (self.width() / COLUMNS as f32, self.height() / ROWS as f32);
        for (place, cell) in grid.iter_mut().enumerate() {
            let x = self.left as f32 + step_x * (place % COLUMNS) as f32;
            let y = self.top as f32 + step_y * (place / COLUMNS) as f32;
            *cell = average(picture, (x, x + step_x), (y, y + step_y));
        }
        grid
    }
}

pub fn average(picture: &Picture, across: (f32, f32), down: (f32, f32)) -> f32 {
    let (mut total, mut weight) = (0., 0.);
    for y in down.0 as usize..down.1.ceil() as usize {
        let tall = down.1.min(y as f32 + 1.) - down.0.max(y as f32);
        for x in across.0 as usize..across.1.ceil() as usize {
            let part = tall * (across.1.min(x as f32 + 1.) - across.0.max(x as f32));
            total += picture.ink(x, y) * part;
            weight += part;
        }
    }
    if weight > 0. { total / weight } else { 0. }
}

impl Line {
    pub fn arrange(mut shapes: Vec<Shape>) -> Vec<Self> {
        shapes.sort_by_key(|shape| shape.top);
        let mut rows: Vec<(usize, Vec<Shape>)> = Vec::new();
        for shape in shapes {
            match rows.last_mut() {
                Some((bottom, row)) if shape.top <= *bottom => {
                    *bottom = shape.bottom.max(*bottom);
                    row.push(shape);
                }
                _ => rows.push((shape.bottom, vec![shape])),
            }
        }
        rows.into_iter().map(|(_, row)| Self::new(row)).collect()
    }

    fn new(mut row: Vec<Shape>) -> Self {
        row.sort_by_key(|shape| shape.left);
        let mut shapes: Vec<Shape> = Vec::new();
        for shape in row {
            match shapes.last_mut() {
                Some(last) if last.is_beside(&shape) => *last = last.join(shape),
                _ => shapes.push(shape),
            }
        }
        let tallest = shapes.iter().map(Shape::height).fold(0., f32::max);
        let tall = shapes.iter().filter(|shape| shape.height() >= tallest * TALL);
        let (heights, bottoms) = tall.map(|shape| (shape.height(), shape.bottom as f32)).unzip();
        Self { shapes, height: middle(heights), bottom: middle(bottoms) }
    }
}

fn middle(mut values: Vec<f32>) -> f32 {
    values.sort_by(f32::total_cmp);
    values.get(values.len() / 2).copied().unwrap_or(1.)
}
