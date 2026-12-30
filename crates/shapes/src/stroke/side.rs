use super::{Cap, Join, Pen};
use crate::{Path, Point};
use std::f32::consts::{FRAC_PI_4, PI};

const STRAIGHT: f32 = 0.9998;

#[derive(Clone, Copy)]
pub(super) struct Piece {
    pub from: Point,
    pub over: Option<Point>,
    pub to: Point,
    pub ways: [Point; 2],
}

impl Piece {
    pub fn back(&self) -> Self {
        Self { from: self.to, over: self.over, to: self.from, ways: [-self.ways[1], -self.ways[0]] }
    }
}

pub(super) struct Side<'a> {
    pub pen: &'a Pen,
    pub half: f32,
    pub result: &'a mut Path,
}

impl Side<'_> {
    pub fn begin(&mut self, piece: &Piece) {
        self.result.move_to(piece.from + piece.ways[0].left() * self.half);
    }

    pub fn end(&mut self) {
        self.result.close();
    }

    pub fn follow(&mut self, piece: &Piece) {
        let [first, second] = piece.ways.map(Point::left);
        let to = piece.to + second * self.half;
        match piece.over {
            Some(over) => self.result.quad_to(over + corner(first, second) * self.half, to),
            None => self.result.line_to(to),
        }
    }

    pub fn join(&mut self, before: &Piece, after: &Piece) {
        let (way, next) = (before.ways[1], after.ways[0]);
        let (pivot, end) = (after.from, after.from + next.left() * self.half);
        let straight = way.dot(next);
        if straight > STRAIGHT {
            self.result.line_to(end);
        } else if way.cross(next) < 0. {
            self.result.line_to(pivot);
            self.result.line_to(end);
        } else {
            match self.pen.join {
                Join::Round => self.around(pivot, way.left(), way.cross(next).atan2(straight).abs()),
                Join::Miter if 2. <= self.pen.miter_limit.powi(2) * (1. + straight) => {
                    self.result.line_to(pivot + corner(way.left(), next.left()) * self.half);
                    self.result.line_to(end);
                }
                Join::Miter | Join::Bevel => self.result.line_to(end),
            }
        }
    }

    pub fn cap(&mut self, place: Point, way: Point) {
        let side = way.left();
        match self.pen.cap {
            Cap::Butt => self.result.line_to(place - side * self.half),
            Cap::Square => {
                self.result.line_to(place + (way + side) * self.half);
                self.result.line_to(place + (way - side) * self.half);
                self.result.line_to(place - side * self.half);
            }
            Cap::Round => self.around(place, side, PI),
        }
    }

    fn around(&mut self, center: Point, from: Point, turn: f32) {
        let parts = (turn / FRAC_PI_4 - 1e-3).ceil().max(1.);
        let (sin, cos) = (turn / parts).sin_cos();
        let mut last = from;
        for _ in 0..parts as u32 {
            let next = last * cos - last.left() * sin;
            self.result.quad_to(center + corner(last, next) * self.half, center + next * self.half);
            last = next;
        }
    }
}

pub(super) fn dot(center: Point, half: f32, cap: Cap, result: &mut Path) {
    let pen = Pen { width: half * 2., cap, join: Join::Miter, miter_limit: 4. };
    let mut side = Side { pen: &pen, half, result };
    let way = crate::at(1., 0.);
    side.begin(&Piece { from: center, over: None, to: center, ways: [way; 2] });
    side.cap(center, way);
    side.cap(center, -way);
    side.end();
}

fn corner(first: Point, second: Point) -> Point {
    (first + second) * (1. + first.dot(second)).recip()
}
