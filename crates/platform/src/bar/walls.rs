use super::Area;
use super::messages::RESERVED;
use super::reserve::{Reserve, Side};
use crate::Result;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP,
};
use windows::core::PCWSTR;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Walls {
    pub sides: [bool; 4],
    pub thickness: f32,
    pub only_free: bool,
}

pub struct Builder {
    walls: Vec<(HWND, Reserve)>,
}

impl Builder {
    pub fn new(class: PCWSTR) -> Self {
        let wall = |_| {
            let window = open(class).ok()?;
            Some((window, Reserve::new(window, RESERVED)))
        };
        Self { walls: Side::ALL.into_iter().filter_map(wall).collect() }
    }

    pub fn is(&self, window: HWND) -> bool {
        self.walls.iter().any(|(known, _)| *known == window)
    }

    pub fn build(&self, wanted: Walls, screen: Area, scale: f32) -> [Option<Area>; 4] {
        let thickness = (wanted.thickness * scale).round() as i32;
        let mut built = [None; 4];
        for (place, ((_, reserve), side)) in self.walls.iter().zip(Side::ALL).enumerate() {
            if self.walls.len() < Side::ALL.len() || !wanted.sides[place] || thickness <= 0 {
                reserve.release();
                continue;
            }
            built[place] = reserve.hold(screen, side, thickness);
            let is_apart = built[place].is_some_and(|wall| !side.touches(wall, screen));
            if wanted.only_free && is_apart {
                built[place] = None;
            }
            if built[place].is_none() {
                reserve.release();
            }
        }
        built
    }

    pub fn moved(&self) {
        self.walls.iter().for_each(|(_, reserve)| reserve.moved());
    }

    pub fn release(&self) {
        self.walls.iter().for_each(|(_, reserve)| reserve.release());
    }

    pub fn forget(&self) {
        self.walls.iter().for_each(|(_, reserve)| reserve.forget());
    }
}

impl Drop for Builder {
    fn drop(&mut self) {
        for (window, reserve) in self.walls.drain(..) {
            drop(reserve);
            let _ = unsafe { DestroyWindow(window) };
        }
    }
}

fn open(class: PCWSTR) -> Result<HWND> {
    let style = WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
    Ok(unsafe { CreateWindowExW(style, class, None, WS_POPUP, 0, 0, 0, 0, None, None, None, None)? })
}

pub fn around(free: Area, walls: [Option<Area>; 4]) -> Area {
    let [left, top, right, bottom] = walls;
    let first = [left.map_or(free.left, |wall| wall.left), top.map_or(free.top, |wall| wall.top)];
    let last = [right.map_or(free.right(), |wall| wall.right()), bottom.map_or(free.bottom(), |wall| wall.bottom())];
    Area { left: first[0], top: first[1], width: last[0] - first[0], height: last[1] - first[1], corner: 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walls_widen_the_free_area_to_their_outer_sides() {
        let free = Area { left: 36, top: 36, width: 1848, height: 996, corner: 0 };
        let left = Area { left: 0, top: 0, width: 36, height: 1032, corner: 0 };
        let right = Area { left: 1884, ..left };
        let top = Area { left: 0, top: 0, width: 1920, height: 36, corner: 0 };
        let whole = around(free, [Some(left), Some(top), Some(right), None]);
        assert_eq!((whole.left, whole.top, whole.width, whole.height), (0, 0, 1920, 1032));
        assert_eq!(around(free, [None; 4]), free);
    }
}
