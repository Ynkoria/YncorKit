use super::Area;
use crate::pin::DESKTOP;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::Shell::{
    QUNS_BUSY, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_STYLE, GetClassNameW, GetForegroundWindow, GetWindowLongPtrW, GetWindowRect, IsIconic, IsWindowVisible,
    IsZoomed,
    WS_CAPTION,
};

pub fn is_covered(screen: Area) -> bool {
    let front = unsafe { GetForegroundWindow() };
    if front.is_invalid() || DESKTOP.contains(&class_of(front).as_str()) {
        return false;
    }
    if !place_of(front).is_some_and(|place| fills(Area::of(place), screen)) {
        return false;
    }
    let (is_large, style) = unsafe { (IsZoomed(front).as_bool(), GetWindowLongPtrW(front, GWL_STYLE) as u32) };
    let is_framed = style & WS_CAPTION.0 == WS_CAPTION.0;
    !is_large || is_exclusive() || !is_framed && is_busy()
}

pub fn is_exclusive() -> bool {
    let state = unsafe { SHQueryUserNotificationState() };
    state.is_ok_and(|state| state == QUNS_RUNNING_D3D_FULL_SCREEN || state == QUNS_PRESENTATION_MODE)
}

fn is_busy() -> bool {
    unsafe { SHQueryUserNotificationState() }.is_ok_and(|state| state == QUNS_BUSY)
}

pub fn is_desktop(window: HWND) -> bool {
    window.is_invalid() || DESKTOP[..2].contains(&class_of(window).as_str())
}

pub fn front_area() -> Option<Area> {
    let front = unsafe { GetForegroundWindow() };
    let is_open = !front.is_invalid() && unsafe { IsWindowVisible(front).as_bool() && !IsIconic(front).as_bool() };
    if !is_open || DESKTOP.contains(&class_of(front).as_str()) {
        return None;
    }
    let [left, top, width, height] = crate::windows_list::place_of(front.0 as isize)?;
    Some(Area { left, top, width, height, corner: 0 })
}

fn fills(place: Area, screen: Area) -> bool {
    place.left <= screen.left
        && place.top <= screen.top
        && place.right() >= screen.right()
        && place.bottom() >= screen.bottom()
}

fn class_of(window: HWND) -> String {
    let mut name = [0; 64];
    let length = unsafe { GetClassNameW(window, &mut name) } as usize;
    String::from_utf16_lossy(&name[..length])
}

fn place_of(window: HWND) -> Option<RECT> {
    let mut place = RECT::default();
    unsafe { GetWindowRect(window, &mut place) }.ok()?;
    Some(place)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_window_over_the_whole_screen_covers_it() {
        let screen = Area { left: 0, top: 0, width: 1920, height: 1080, corner: 0 };
        assert!(fills(screen, screen));
        assert!(fills(Area { left: -8, top: -8, width: 1936, height: 1096, corner: 0 }, screen));
        assert!(!fills(Area { height: 1032, ..screen }, screen));
        assert!(!fills(Area { left: 1920, ..screen }, screen));
    }
}
