use crate::Result;
use crate::shortcut::ScreenPoint;
use std::ptr;
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CAPTUREBLT, ClientToScreen, CreateCompatibleDC,
    CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, GdiFlush, GetDC, GetMonitorInfoW,
    MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint, ReleaseDC, SRCCOPY, SelectObject,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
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

pub fn wait_for_redraw() {
    for _ in 0..2 {
        let _ = unsafe { DwmFlush() };
    }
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
    copy_screen(area)
}

pub fn capture_inside(window: isize, [left, top, width, height]: [u32; 4]) -> Result<Capture> {
    let mut corner = POINT { x: left as i32, y: top as i32 };
    unsafe { ClientToScreen(HWND(window as _), &mut corner) }.ok()?;
    copy_screen(RECT {
        left: corner.x,
        top: corner.y,
        right: corner.x + width as i32,
        bottom: corner.y + height as i32,
    })
}

fn copy_screen(area: RECT) -> Result<Capture> {
    let (width, height) = (area.right - area.left, area.bottom - area.top);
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
        let screen = GetDC(None);
        if screen.is_invalid() {
            return Err(Error::from_thread());
        }
        let memory = CreateCompatibleDC(Some(screen));
        let result = CreateDIBSection(Some(screen), &details, DIB_RGB_COLORS, &mut data, None, 0)
            .and_then(|bitmap| {
                let previous = SelectObject(memory, bitmap.into());
                let mode = SRCCOPY | CAPTUREBLT;
                let (left, top) = (area.left, area.top);
                let copied = BitBlt(memory, 0, 0, width, height, Some(screen), left, top, mode);
                let _ = GdiFlush();
                let pixels = copied.map(|()| {
                    std::slice::from_raw_parts(data.cast::<u8>(), length).to_vec()
                });
                SelectObject(memory, previous);
                let _ = DeleteObject(bitmap.into());
                pixels
            });
        let _ = DeleteDC(memory);
        ReleaseDC(None, screen);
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
