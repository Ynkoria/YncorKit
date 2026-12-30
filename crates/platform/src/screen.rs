use crate::Result;
use crate::shortcut::ScreenPoint;
use crate::windows_list::place_of;
use std::ptr;
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CAPTUREBLT, ClientToScreen, CreateCompatibleBitmap, CreateCompatibleDC,
    HDC,     CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, GdiFlush, GetDC, GetMonitorInfoW,
    HALFTONE, SetStretchBltMode, StretchBlt,
    MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint, ReleaseDC, SRCCOPY, SelectObject,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI, MDT_RAW_DPI};
use windows::Win32::Storage::Xps::{PRINT_WINDOW_FLAGS, PrintWindow};
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetWindowRect, IsHungAppWindow, IsIconic, PW_RENDERFULLCONTENT,
};
use windows::core::Error;

pub struct Capture {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl Capture {
    pub fn color_at(&self, x: i32, y: i32) -> Option<[u8; 3]> {
        let (x, y) = (u32::try_from(x).ok()?, u32::try_from(y).ok()?);
        if x >= self.width || y >= self.height {
            return None;
        }
        let start = (y as usize * self.width as usize + x as usize) * 4;
        let pixel = self.pixels.get(start..start + 3)?;
        Some([pixel[2], pixel[1], pixel[0]])
    }

    pub fn part(&self, left: u32, top: u32, width: u32, height: u32) -> Option<Self> {
        let width = width.min(self.width.checked_sub(left)?);
        let height = height.min(self.height.checked_sub(top)?);
        if width == 0 || height == 0 {
            return None;
        }
        let row = self.width as usize * 4;
        let (start, length) = (left as usize * 4, width as usize * 4);
        let pixels = self
            .pixels
            .chunks_exact(row)
            .skip(top as usize)
            .take(height as usize)
            .flat_map(|line| &line[start..start + length])
            .copied()
            .collect();
        Some(Self { width, height, pixels })
    }
}

pub fn pointer() -> ScreenPoint {
    let mut point = POINT::default();
    let _ = unsafe { GetCursorPos(&mut point) };
    ScreenPoint { x: point.x, y: point.y }
}

pub fn place_on_screen(at: ScreenPoint) -> Result<(f32, f32)> {
    let (area, scale) = area_at(at)?;
    Ok(((at.x - area.left) as f32 / scale, (at.y - area.top) as f32 / scale))
}

pub fn dots_per_inch(at: ScreenPoint) -> Option<f32> {
    let (mut across, mut down) = (0, 0);
    unsafe {
        let monitor = MonitorFromPoint(POINT { x: at.x, y: at.y }, MONITOR_DEFAULTTONEAREST);
        GetDpiForMonitor(monitor, MDT_RAW_DPI, &mut across, &mut down).ok()?;
    }
    let is_likely = across.abs_diff(down) * 10 <= across && (40..=600).contains(&across);
    is_likely.then_some((across + down) as f32 / 2.)
}

pub fn wait_for_redraw() {
    for _ in 0..2 {
        let _ = unsafe { DwmFlush() };
    }
}

pub fn monitor(at: ScreenPoint) -> Result<[i32; 4]> {
    let (area, _) = area_at(at)?;
    Ok([area.left, area.top, area.right - area.left, area.bottom - area.top])
}

pub(crate) fn area_at(at: ScreenPoint) -> Result<(RECT, f32)> {
    screen_at(at).map(|(screen, scale)| (screen.rcMonitor, scale))
}

pub(crate) fn work_area_at(at: ScreenPoint) -> Result<(RECT, f32)> {
    screen_at(at).map(|(screen, scale)| (screen.rcWork, scale))
}

fn screen_at(at: ScreenPoint) -> Result<(MONITORINFO, f32)> {
    let mut screen = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let (mut dpi, mut same) = (96, 96);
    unsafe {
        let monitor = MonitorFromPoint(POINT { x: at.x, y: at.y }, MONITOR_DEFAULTTONEAREST);
        GetMonitorInfoW(monitor, &mut screen).ok()?;
        GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut same)?;
    }
    Ok((screen, dpi as f32 / 96.))
}

pub fn capture(at: ScreenPoint) -> Result<Capture> {
    let (area, _) = area_at(at)?;
    copy_screen(area, None)
}

pub fn capture_window(window: isize, room: (i32, i32)) -> Result<Capture> {
    let window = HWND(window as _);
    let [left, top, width, height] = place_of(window.0 as isize).ok_or_else(Error::empty)?;
    let mut whole = RECT::default();
    unsafe {
        if IsIconic(window).as_bool() || IsHungAppWindow(window).as_bool() {
            return Err(Error::empty());
        }
        GetWindowRect(window, &mut whole)?;
        let screen = GetDC(None);
        let sheet = CreateCompatibleDC(Some(screen));
        let (across, down) = (whole.right - whole.left, whole.bottom - whole.top);
        let bitmap = CreateCompatibleBitmap(screen, across, down);
        let previous = SelectObject(sheet, bitmap.into());
        let is_drawn = PrintWindow(window, sheet, PRINT_WINDOW_FLAGS(PW_RENDERFULLCONTENT)).as_bool();
        let (left, top) = (left - whole.left, top - whole.top);
        let area = RECT { left, top, right: left + width, bottom: top + height };
        let capture = copy_from(sheet, area, Some(small(area, room)));
        SelectObject(sheet, previous);
        let _ = DeleteObject(bitmap.into());
        let _ = DeleteDC(sheet);
        ReleaseDC(None, screen);
        let mut capture = capture.and_then(|capture| {
            if is_drawn { Ok(capture) } else { Err(Error::empty()) }
        })?;
        make_solid(&mut capture);
        Ok(capture)
    }
}

fn small(area: RECT, room: (i32, i32)) -> (i32, i32) {
    let (width, height) = (area.right - area.left, area.bottom - area.top);
    let scale = (room.0 as f32 / width as f32).min(room.1 as f32 / height as f32).min(1.);
    let small = |side: i32| ((side as f32 * scale) as i32).max(1);
    (small(width), small(height))
}

fn make_solid(capture: &mut Capture) {
    capture.pixels.iter_mut().skip(3).step_by(4).for_each(|alpha| *alpha = u8::MAX);
}

pub fn capture_small(at: ScreenPoint, room: (i32, i32)) -> Result<Capture> {
    let (area, _) = area_at(at)?;
    let mut capture = copy_screen(area, Some(small(area, room)))?;
    make_solid(&mut capture);
    Ok(capture)
}

pub fn capture_inside(window: isize, [left, top, width, height]: [u32; 4]) -> Result<Capture> {
    let mut corner = POINT { x: left as i32, y: top as i32 };
    unsafe { ClientToScreen(HWND(window as _), &mut corner) }.ok()?;
    copy_screen(RECT {
        left: corner.x,
        top: corner.y,
        right: corner.x + width as i32,
        bottom: corner.y + height as i32,
    }, None)
}

pub(crate) fn copy_screen(area: RECT, size: Option<(i32, i32)>) -> Result<Capture> {
    let screen = unsafe { GetDC(None) };
    if screen.is_invalid() {
        return Err(Error::from_thread());
    }
    let capture = copy_from(screen, area, size);
    unsafe { ReleaseDC(None, screen) };
    capture
}

fn copy_from(origin: HDC, area: RECT, size: Option<(i32, i32)>) -> Result<Capture> {
    let (across, down) = (area.right - area.left, area.bottom - area.top);
    let (width, height) = size.unwrap_or((across, down));
    let details = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let length = width as usize * height as usize * 4;
    let mut data = ptr::null_mut();
    unsafe {
        let memory = CreateCompatibleDC(Some(origin));
        let result = CreateDIBSection(Some(origin), &details, DIB_RGB_COLORS, &mut data, None, 0)
            .and_then(|bitmap| {
                let previous = SelectObject(memory, bitmap.into());
                let mode = SRCCOPY | CAPTUREBLT;
                let (left, top) = (area.left, area.top);
                let source = Some(origin);
                let copied = if (width, height) == (across, down) {
                    BitBlt(memory, 0, 0, width, height, source, left, top, mode)
                } else {
                    SetStretchBltMode(memory, HALFTONE);
                    StretchBlt(memory, 0, 0, width, height, source, left, top, across, down, mode)
                        .ok()
                };
                let _ = GdiFlush();
                let pixels = copied.map(|()| {
                    std::slice::from_raw_parts(data.cast::<u8>(), length).to_vec()
                });
                SelectObject(memory, previous);
                let _ = DeleteObject(bitmap.into());
                pixels
            });
        let _ = DeleteDC(memory);
        Ok(Capture {
            width: width as u32,
            height: height as u32,
            pixels: result?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_keeps_the_right_pixels() {
        let pixels = (0..12u8).flat_map(|value| [value, 0, 100 + value, 255]).collect();
        let capture = Capture { width: 4, height: 3, pixels };
        assert_eq!(capture.color_at(3, 2), Some([111, 0, 11]));
        assert_eq!(capture.color_at(4, 0), None);
        assert_eq!(capture.color_at(-1, 0), None);
        let part = capture.part(2, 1, 9, 9);
        assert_eq!(part.as_ref().map(|part| (part.width, part.height)), Some((2, 2)));
        let colors = part.map(|part| [part.color_at(0, 0), part.color_at(1, 1)]);
        assert_eq!(colors, Some([Some([106, 0, 6]), Some([111, 0, 11])]));
        assert!(capture.part(4, 0, 1, 1).is_none());
    }
}
