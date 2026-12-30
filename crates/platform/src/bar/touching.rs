use super::{Area, Edge};
use crate::windows_list::{is_cloaked, place_of};
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GWL_EXSTYLE, GetWindowLongPtrW, IsIconic, IsWindowVisible, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT,
};
use windows::core::BOOL;

const NEAR: i32 = 3;
const SMALLEST: i32 = 24;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Touching {
    pub left: i32,
    pub right: i32,
}

pub fn touching(shelf: Area, edge: Edge) -> Vec<Touching> {
    let mut windows: Vec<HWND> = Vec::new();
    let _ = unsafe { EnumWindows(Some(keep), LPARAM(&raw mut windows as isize)) };
    let near = windows.into_iter().filter_map(|window| {
        let [left, top, width, height] = place_of(window.0 as isize)?;
        let place = Area { left, top, width, height, corner: 0 };
        let is_far = match edge {
            Edge::Bottom => place.top >= shelf.top || place.bottom() < shelf.top - NEAR,
            Edge::Top => place.bottom() <= shelf.bottom() || place.top > shelf.bottom() + NEAR,
        };
        if is_far || !is_shown(window) {
            return None;
        }
        Some(place)
    });
    share(shelf, near)
}

fn share(shelf: Area, windows: impl Iterator<Item = Area>) -> Vec<Touching> {
    let mut free = vec![(shelf.left, shelf.right())];
    let mut found = Vec::new();
    for place in windows {
        let mut left_over = Vec::new();
        for (first, last) in free {
            let (left, right) = (first.max(place.left), last.min(place.right()));
            if right - left < SMALLEST {
                left_over.push((first, last));
                continue;
            }
            found.push(Touching { left, right });
            left_over.extend([(first, left), (right, last)].into_iter().filter(|(a, b)| a < b));
        }
        free = left_over;
        if free.is_empty() {
            break;
        }
    }
    found.sort_by_key(|part| part.left);
    found
}

fn is_shown(window: HWND) -> bool {
    unsafe {
        let style = GetWindowLongPtrW(window, GWL_EXSTYLE) as u32;
        let is_aside = style & WS_EX_TRANSPARENT.0 != 0
            || style & WS_EX_TOOLWINDOW.0 != 0 && style & WS_EX_NOACTIVATE.0 != 0;
        IsWindowVisible(window).as_bool()
            && !IsIconic(window).as_bool()
            && !is_aside
            && !is_cloaked(window.0 as isize)
    }
}

unsafe extern "system" fn keep(window: HWND, windows: LPARAM) -> BOOL {
    let windows = unsafe { &mut *(windows.0 as *mut Vec<HWND>) };
    windows.push(window);
    true.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHELF: Area = Area { left: 0, top: 1000, width: 1000, height: 40, corner: 0 };

    fn place(left: i32, width: i32) -> Area {
        Area { left, top: 0, width, height: 1000, corner: 0 }
    }

    #[test]
    fn the_front_window_takes_its_part_first() {
        let windows = [place(200, 300), place(0, 1000), place(0, 9)];
        let found = share(SHELF, windows.into_iter());
        let parts: Vec<_> = found.iter().map(|part| (part.left, part.right)).collect();
        assert_eq!(parts, [(0, 200), (200, 500), (500, 1000)]);
    }

    #[test]
    fn narrow_and_far_windows_are_left_out() {
        let windows = [place(990, 300), place(-200, 200)];
        assert!(share(SHELF, windows.into_iter()).is_empty());
    }
}
