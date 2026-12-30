use crate::Result;
use crate::overlay::frame_of;
use serde::{Deserialize, Serialize};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    CombineRgn, CreateRectRgn, CreateRoundRectRgn, DeleteObject, RGN_OR, SetWindowRgn,
};
use windows::Win32::UI::WindowsAndMessaging::{
    ASFW_ANY, AllowSetForegroundWindow, GWL_EXSTYLE, GetWindowLongPtrW, HWND_TOPMOST, SW_HIDE,
    SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SetWindowLongPtrW, SetWindowPos, ShowWindow, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Edge {
    #[default]
    Bottom,
    Top,
}

impl Edge {
    pub const ALL: [Self; 2] = [Self::Bottom, Self::Top];

    pub fn name(self) -> &'static str {
        match self {
            Self::Bottom => "bottom",
            Self::Top => "top",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Area {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
    pub corner: i32,
}

impl Area {
    pub fn right(&self) -> i32 {
        self.left + self.width
    }

    pub fn bottom(&self) -> i32 {
        self.top + self.height
    }

    pub(crate) fn of(area: RECT) -> Self {
        Self {
            left: area.left,
            top: area.top,
            width: area.right - area.left,
            height: area.bottom - area.top,
            corner: 0,
        }
    }

    pub(crate) fn rect(&self) -> RECT {
        RECT { left: self.left, top: self.top, right: self.right(), bottom: self.bottom() }
    }
}

pub fn height_room(shelf: Area, edge: Edge, room: i32) -> Area {
    let top = if edge == Edge::Bottom { shelf.top - room } else { shelf.top };
    Area { top, height: shelf.height + room, ..shelf }
}

pub fn put(window: isize, area: Area) -> Result<()> {
    let window = HWND(window as _);
    for _ in 0..2 {
        let frame = frame_of(window)?;
        unsafe {
            SetWindowPos(
                window,
                Some(HWND_TOPMOST),
                area.left - frame.left,
                area.top - frame.top,
                area.width + frame.left + frame.right,
                area.height + frame.top + frame.bottom,
                SWP_NOACTIVATE,
            )?;
        }
    }
    Ok(())
}

pub fn cut(window: isize, pieces: &[Area]) -> Result<()> {
    let window = HWND(window as _);
    let frame = frame_of(window)?;
    unsafe {
        let whole = CreateRectRgn(0, 0, 0, 0);
        for piece in pieces {
            let (left, top) = (piece.left + frame.left, piece.top + frame.top);
            let (right, bottom) = (left + piece.width + 1, top + piece.height + 1);
            let round = piece.corner * 2;
            let part = CreateRoundRectRgn(left, top, right, bottom, round, round);
            CombineRgn(Some(whole), Some(whole), Some(part), RGN_OR);
            let _ = DeleteObject(part.into());
        }
        if SetWindowRgn(window, Some(whole), true) == 0 {
            let _ = DeleteObject(whole.into());
        }
    }
    Ok(())
}

pub fn show(window: isize, is_shown: bool) {
    let command = if is_shown { SW_SHOWNOACTIVATE } else { SW_HIDE };
    let _ = unsafe { ShowWindow(HWND(window as _), command) };
}

pub fn let_through(window: isize) {
    let window = HWND(window as _);
    unsafe {
        let style = GetWindowLongPtrW(window, GWL_EXSTYLE);
        let wanted = (WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW).0 as isize;
        SetWindowLongPtrW(window, GWL_EXSTYLE, style | wanted);
    }
}

pub fn allow_front() {
    let _ = unsafe { AllowSetForegroundWindow(ASFW_ANY) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_free_room_grows_away_from_the_edge() {
        let shelf = Area { left: 0, top: 1036, width: 1920, height: 44, corner: 0 };
        let below = height_room(shelf, Edge::Bottom, 60);
        assert_eq!((below.top, below.bottom()), (976, 1080));
        let shelf = Area { top: 0, ..shelf };
        let above = height_room(shelf, Edge::Top, 60);
        assert_eq!((above.top, above.bottom()), (0, 104));
    }
}
