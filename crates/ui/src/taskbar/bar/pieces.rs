use gpui::*;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use crate::taskbar::settings::Part;
use yncorkit_platform::bar::Area;

const EDGE: i32 = 1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub area: Bounds<Pixels>,
    pub corner: f32,
    pub pill: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Spot {
    Part(Part),
    Cell(usize),
}

#[derive(Clone, Default)]
pub struct Spots {
    places: Rc<RefCell<HashMap<Spot, (f32, f32)>>>,
    has_moved: Rc<Cell<bool>>,
}

impl Spots {
    pub fn place(&self, spot: Spot) -> Option<(f32, f32)> {
        self.places.borrow().get(&spot).copied()
    }

    pub fn have_moved(&self) -> bool {
        self.has_moved.take()
    }

    pub fn clear(&self) {
        self.places.borrow_mut().clear();
    }

    pub fn measure(&self, spot: Spot) -> impl IntoElement + use<> {
        let spots = self.clone();
        let keep = move |area: Bounds<Pixels>, _: &mut Window, _: &mut App| {
            let place = (f32::from(area.left()), f32::from(area.right()));
            if spots.places.borrow_mut().insert(spot, place) != Some(place) {
                spots.has_moved.set(true);
            }
        };
        canvas(keep, |_, (), _, _| ()).absolute().inset_0().size_full()
    }
}

#[derive(Clone, Default)]
pub struct Pieces(Rc<RefCell<Vec<Piece>>>);

impl Pieces {
    pub fn clear(&self) {
        self.0.borrow_mut().clear();
    }

    pub fn all(&self) -> Vec<Piece> {
        self.0.borrow().clone()
    }

    pub fn measure(&self, corner: f32, pill: Option<usize>) -> impl IntoElement + use<> {
        let pieces = self.0.clone();
        let add = move |area, _: &mut Window, _: &mut App| {
            pieces.borrow_mut().push(Piece { area, corner, pill });
        };
        canvas(add, |_, (), _, _| ()).absolute().inset_0().size_full()
    }
}

pub fn native(piece: &Piece, scale: f32) -> Area {
    let at = |place: Pixels| f32::from(place) * scale;
    let (left, top) = (at(piece.area.left()).floor() as i32, at(piece.area.top()).floor() as i32);
    let (right, bottom) = (at(piece.area.right()).ceil() as i32, at(piece.area.bottom()).ceil() as i32);
    let edge = if piece.corner > 0. { EDGE } else { 0 };
    Area {
        left: left - edge,
        top: top - edge,
        width: right - left + edge * 2,
        height: bottom - top + edge * 2,
        corner: (piece.corner * scale).round() as i32,
    }
}

#[cfg(test)]
mod tests {
    use super::{Piece, native};
    use gpui::{bounds, point, px, size};

    #[test]
    fn a_round_piece_keeps_its_soft_edge() {
        let area = bounds(point(px(10.), px(4.)), size(px(100.), px(40.)));
        let round = native(&Piece { area, corner: 20., pill: Some(0) }, 1.5);
        assert_eq!((round.left, round.top, round.width, round.height, round.corner), (14, 5, 152, 62, 30));
        let flat = native(&Piece { area, corner: 0., pill: Some(0) }, 1.);
        assert_eq!((flat.left, flat.top, flat.width, flat.height), (10, 4, 100, 40));
    }
}
