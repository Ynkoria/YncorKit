use super::*;
use crate::{FillRule, at, coverage};

const PEN: Pen = Pen { width: 4., cap: Cap::Butt, join: Join::Miter, miter_limit: 4. };

fn area(path: &Path, pen: &Pen) -> f32 {
    coverage(&outline(path, pen), FillRule::NonZero, 40, 40).iter().sum()
}

fn corner() -> Path {
    let mut path = Path::default();
    path.move_to(at(10., 30.));
    path.line_to(at(10., 10.));
    path.line_to(at(30., 10.));
    path
}

fn near(found: f32, wanted: f32) {
    assert!((found - wanted).abs() < 0.5, "{found} {wanted}");
}

#[test]
fn joins_fill_the_corner() {
    let round = std::f32::consts::PI;
    near(area(&corner(), &PEN), 160.);
    near(area(&corner(), &Pen { join: Join::Bevel, ..PEN }), 158.);
    near(area(&corner(), &Pen { join: Join::Round, ..PEN }), 156. + round);
    near(area(&corner(), &Pen { miter_limit: 1., ..PEN }), 158.);
}

#[test]
fn caps_make_ends_longer() {
    let round = std::f32::consts::PI * 4.;
    near(area(&corner(), &Pen { cap: Cap::Square, ..PEN }), 176.);
    near(area(&corner(), &Pen { cap: Cap::Round, ..PEN }), 160. + round);
    let mut dot = Path::default();
    dot.move_to(at(20., 20.));
    dot.line_to(at(20., 20.));
    near(area(&dot, &PEN), 0.);
    near(area(&dot, &Pen { cap: Cap::Round, ..PEN }), round);
    near(area(&dot, &Pen { cap: Cap::Square, ..PEN }), 16.);
}

#[test]
fn a_closed_ring_has_a_hole() {
    let mut ring = Path::default();
    ring.move_to(at(32., 20.));
    ring.arc_to(at(12., 12.), 0., (false, true), at(8., 20.), 0.01);
    ring.arc_to(at(12., 12.), 0., (false, true), at(32., 20.), 0.01);
    ring.close();
    near(area(&ring, &PEN), std::f32::consts::PI * (14. * 14. - 100.));
}
