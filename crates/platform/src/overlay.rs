use crate::Result;
use crate::screen::{area_at, work_area_at};
use crate::shortcut::ScreenPoint;
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Dwm::{
    DWMNCRP_DISABLED, DWMWA_NCRENDERING_POLICY, DWMWA_WINDOW_CORNER_PREFERENCE,
    DWMWCP_DONOTROUND, DWMWCP_ROUND, DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::System::Registry::HKEY_CURRENT_USER;
use windows::Win32::UI::WindowsAndMessaging::{
    GetClientRect, GetWindowRect, HWND_TOPMOST, IsIconic, IsWindowVisible, SPI_GETCLIENTAREAANIMATION, SW_HIDE, SW_RESTORE, SW_SHOW, SWP_NOACTIVATE,
    SWP_SHOWWINDOW,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SetForegroundWindow, SetWindowDisplayAffinity, SetWindowPos, ShowWindow,
    SystemParametersInfoW, WDA_EXCLUDEFROMCAPTURE,
};
use windows::core::BOOL;

const COLORS: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Overlay {
    pub center: ScreenPoint,
    pub scale: f32,
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

#[derive(Clone, Copy)]
pub struct Dock {
    pub top: f32,
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub takes_focus: bool,
}

impl Overlay {
    pub fn contains(&self, point: ScreenPoint) -> bool {
        (self.left..self.left + self.width).contains(&point.x)
            && (self.top..self.top + self.height).contains(&point.y)
    }

    fn widened(&self, extra: i32, first: i32, last: i32) -> (Self, Side) {
        let mut wide = *self;
        wide.width += extra;
        if self.left + wide.width <= last {
            return (wide, Side::Right);
        }
        if self.left - extra >= first {
            wide.left -= extra;
            return (wide, Side::Left);
        }
        let shift = self.left - inside(self.left, first, last - wide.width);
        wide.left -= shift;
        wide.center.x -= shift;
        (wide, Side::Right)
    }
}

pub fn prepare(window: isize) {
    let set = |attribute, value: i32| unsafe {
        let size = size_of::<i32>() as u32;
        DwmSetWindowAttribute(HWND(window as _), attribute, (&raw const value).cast(), size)
    };
    let _ = set(DWMWA_NCRENDERING_POLICY, DWMNCRP_DISABLED.0);
    let _ = set(DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND.0);
}

pub fn round(window: isize) {
    let corners = DWMWCP_ROUND.0;
    let _ = unsafe {
        DwmSetWindowAttribute(
            HWND(window as _),
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&raw const corners).cast(),
            size_of::<i32>() as u32,
        )
    };
}

pub fn keep_out_of_recordings(window: isize) {
    let _ = unsafe { SetWindowDisplayAffinity(HWND(window as _), WDA_EXCLUDEFROMCAPTURE) };
}

pub fn room(at: ScreenPoint) -> Result<(f32, f32)> {
    let (area, scale) = area_at(at)?;
    Ok(((area.right - area.left) as f32 / scale, (area.bottom - area.top) as f32 / scale))
}

pub fn show(window: isize, at: ScreenPoint, width: f32, height: f32) -> Result<Overlay> {
    let (area, scale) = area_at(at)?;
    let (width, height) = ((width * scale).round() as i32, (height * scale).round() as i32);
    let left = inside(at.x - width / 2, area.left, area.right - width);
    let top = inside(at.y - height / 2, area.top, area.bottom - height);
    place(window, left, top, width, height)?;
    Ok(Overlay {
        center: ScreenPoint {
            x: left + width / 2,
            y: top + height / 2,
        },
        scale,
        left,
        top,
        width,
        height,
    })
}

pub fn widen(window: isize, overlay: &Overlay, extra: f32) -> Result<(Overlay, Side)> {
    let (area, _) = area_at(overlay.center)?;
    let extra = (extra * overlay.scale).round() as i32;
    let (wide, side) = overlay.widened(extra, area.left, area.right);
    place(window, wide.left, wide.top, wide.width, wide.height)?;
    Ok((wide, side))
}

pub fn reveal(window: isize) {
    let window = HWND(window as _);
    unsafe {
        let command = if IsIconic(window).as_bool() { SW_RESTORE } else { SW_SHOW };
        let _ = ShowWindow(window, command);
        let _ = SetForegroundWindow(window);
    }
}

pub fn dock(window: isize, at: ScreenPoint, dock: Dock) -> Result<()> {
    let (area, scale) = work_area_at(at)?;
    let length = |value: f32| (value * scale).round() as i32;
    let full = area.right - area.left;
    let width = dock.width.map_or(full, |width| length(width).min(full));
    let top = area.top + length(dock.top);
    let room = area.bottom - top;
    let height = dock.height.map_or(room, |height| length(height).min(room));
    let left = area.right - width;
    move_to(window, left, top, width, height)?;
    move_to(window, left, top, width, height)?;
    if dock.takes_focus {
        let _ = unsafe { SetForegroundWindow(HWND(window as _)) };
    }
    Ok(())
}

pub fn cover(window: isize, at: ScreenPoint) -> Result<()> {
    let (area, _) = area_at(at)?;
    let (width, height) = (area.right - area.left, area.bottom - area.top);
    place(window, area.left, area.top, width, height)?;
    place(window, area.left, area.top, width, height)
}

fn place(window: isize, left: i32, top: i32, width: i32, height: i32) -> Result<()> {
    move_to(window, left, top, width, height)?;
    let _ = unsafe { SetForegroundWindow(HWND(window as _)) };
    Ok(())
}

fn move_to(window: isize, left: i32, top: i32, width: i32, height: i32) -> Result<()> {
    let window = HWND(window as _);
    let frame = frame_of(window)?;
    unsafe {
        SetWindowPos(
            window,
            Some(HWND_TOPMOST),
            left - frame.left,
            top - frame.top,
            width + frame.left + frame.right,
            height + frame.top + frame.bottom,
            SWP_SHOWWINDOW | SWP_NOACTIVATE,
        )?;
    }
    Ok(())
}

pub(crate) fn frame_of(window: HWND) -> Result<RECT> {
    let (mut outside, mut inside, mut corner) = (RECT::default(), RECT::default(), POINT::default());
    unsafe {
        GetWindowRect(window, &mut outside)?;
        GetClientRect(window, &mut inside)?;
        ClientToScreen(window, &mut corner).ok()?;
    }
    Ok(RECT {
        left: corner.x - outside.left,
        top: corner.y - outside.top,
        right: outside.right - corner.x - inside.right,
        bottom: outside.bottom - corner.y - inside.bottom,
    })
}

fn inside(value: i32, first: i32, last: i32) -> i32 {
    value.min(last).max(first)
}

pub fn screen_is_taken() -> bool {
    windows_core::link!("gdi32.dll" "system" fn D3DKMTCheckExclusiveOwnership() -> bool);
    unsafe { D3DKMTCheckExclusiveOwnership() }
}

pub fn is_seen(window: isize) -> bool {
    let window = HWND(window as _);
    unsafe { IsWindowVisible(window).as_bool() && !IsIconic(window).as_bool() }
}

pub fn hide(window: isize) {
    let _ = unsafe { ShowWindow(HWND(window as _), SW_HIDE) };
}

pub fn animations_enabled() -> bool {
    let mut enabled = BOOL(1);
    let flags = SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0);
    let target = Some((&raw mut enabled).cast());
    let _ = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, target, flags) };
    enabled.as_bool()
}

pub fn transparency_enabled() -> bool {
    crate::registry::number(HKEY_CURRENT_USER, COLORS, "EnableTransparency") != Some(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wheel_slides_back_onto_the_screen() {
        assert_eq!(inside(-200, 0, 1500), 0);
        assert_eq!(inside(1900, 0, 1500), 1500);
        assert_eq!(inside(700, 0, 1500), 700);
        assert_eq!(inside(-1900, -1920, -420), -1900);
    }

    #[test]
    fn a_panel_opens_where_there_is_room() {
        let wheel = |left| Overlay {
            center: ScreenPoint { x: left + 200, y: 200 },
            scale: 1.,
            left,
            top: 0,
            width: 400,
            height: 400,
        };
        let (wide, side) = wheel(100).widened(600, 0, 1920);
        assert_eq!((wide.left, wide.width, side), (100, 1000, Side::Right));
        let (wide, side) = wheel(1500).widened(600, 0, 1920);
        assert_eq!((wide.left, wide.center.x, side), (900, 1700, Side::Left));
        let (wide, side) = wheel(400).widened(600, 0, 1280);
        assert_eq!((wide.left, wide.center.x, side), (280, 480, Side::Right));
    }
}
