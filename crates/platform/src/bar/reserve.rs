use super::sweep::data;
use super::{Area, Edge};
use std::cell::Cell;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Shell::{
    ABE_BOTTOM, ABE_LEFT, ABE_RIGHT, ABE_TOP, ABM_GETSTATE, ABM_GETTASKBARPOS, ABM_NEW, ABM_QUERYPOS,
    ABM_REMOVE, ABM_SETPOS, ABM_WINDOWPOSCHANGED, ABS_AUTOHIDE, SHAppBarMessage,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Top,
    Right,
    Bottom,
}

impl Side {
    pub const ALL: [Self; 4] = [Self::Left, Self::Top, Self::Right, Self::Bottom];

    fn number(self) -> u32 {
        match self {
            Self::Left => ABE_LEFT,
            Self::Top => ABE_TOP,
            Self::Right => ABE_RIGHT,
            Self::Bottom => ABE_BOTTOM,
        }
    }

    pub fn touches(self, place: Area, screen: Area) -> bool {
        match self {
            Self::Left => place.left == screen.left,
            Self::Top => place.top == screen.top,
            Self::Right => place.right() == screen.right(),
            Self::Bottom => place.bottom() == screen.bottom(),
        }
    }
}

impl From<Edge> for Side {
    fn from(edge: Edge) -> Self {
        if edge == Edge::Bottom { Self::Bottom } else { Self::Top }
    }
}

pub struct Reserve {
    window: HWND,
    message: u32,
    is_held: Cell<bool>,
    place: Cell<Option<(Area, Side)>>,
}

impl Reserve {
    pub fn new(window: HWND, message: u32) -> Self {
        Self { window, message, is_held: Cell::new(false), place: Cell::new(None) }
    }

    pub fn forget(&self) {
        self.is_held.set(false);
        self.place.set(None);
    }

    pub fn hold(&self, screen: Area, side: Side, thickness: i32) -> Option<Area> {
        let mut data = data(self.window);
        data.uCallbackMessage = self.message;
        if !self.is_held.get() {
            if unsafe { SHAppBarMessage(ABM_NEW, &mut data) } == 0 {
                return None;
            }
            self.is_held.set(true);
        }
        data.uEdge = side.number();
        data.rc = screen.rect();
        unsafe { SHAppBarMessage(ABM_QUERYPOS, &mut data) };
        match side {
            Side::Left => data.rc.right = data.rc.left + thickness,
            Side::Top => data.rc.bottom = data.rc.top + thickness,
            Side::Right => data.rc.left = data.rc.right - thickness,
            Side::Bottom => data.rc.top = data.rc.bottom - thickness,
        }
        if self.place.get() != Some((Area::of(data.rc), side)) {
            unsafe { SHAppBarMessage(ABM_SETPOS, &mut data) };
        }
        let place = Area::of(data.rc);
        self.place.set(Some((place, side)));
        let depth = if matches!(side, Side::Left | Side::Right) { place.width } else { place.height };
        (depth >= thickness && place.width > 0 && place.height > 0).then_some(place)
    }

    pub fn moved(&self) {
        if self.is_held.get() {
            unsafe { SHAppBarMessage(ABM_WINDOWPOSCHANGED, &mut data(self.window)) };
        }
    }

    pub fn release(&self) {
        self.place.set(None);
        if self.is_held.replace(false) {
            unsafe { SHAppBarMessage(ABM_REMOVE, &mut data(self.window)) };
        }
    }
}

impl Drop for Reserve {
    fn drop(&mut self) {
        self.release();
    }
}

pub fn hides_at(edge: Edge) -> bool {
    let mut data = data(HWND::default());
    let hides = unsafe { SHAppBarMessage(ABM_GETSTATE, &mut data) } as u32 & ABS_AUTOHIDE != 0;
    let is_known = hides && unsafe { SHAppBarMessage(ABM_GETTASKBARPOS, &mut data) } != 0;
    is_known && data.uEdge == Side::from(edge).number()
}
