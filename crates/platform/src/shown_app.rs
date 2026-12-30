use crate::process::program_of;
use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT};
use windows::Win32::Graphics::Dwm::{DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, GA_ROOT, GetAncestor, GetForegroundWindow, GetWindowRect,
    GetWindowThreadProcessId, WindowFromPoint,
};
use windows::core::BOOL;

const FRAME: &str = "ApplicationFrameHost";
const SHELL: [&str; 4] = ["explorer", "SearchHost", "StartMenuExperienceHost", "ShellExperienceHost"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShownApp {
    pub process: u32,
    pub name: String,
}

pub fn shown_app(area: [i32; 4]) -> Option<ShownApp> {
    find(area).map(|(_, app)| app)
}

pub fn shown_window(area: [i32; 4]) -> Option<[i32; 4]> {
    let (window, _) = find(area)?;
    let mut place = RECT::default();
    let target = (&raw mut place).cast();
    let size = size_of::<RECT>() as u32;
    unsafe { DwmGetWindowAttribute(window, DWMWA_EXTENDED_FRAME_BOUNDS, target, size) }.ok()?;
    let [left, top] = [place.left.max(area[0]), place.top.max(area[1])];
    let (right, bottom) = (place.right.min(area[0] + area[2]), place.bottom.min(area[1] + area[3]));
    Some([left, top, right - left, bottom - top])
}

fn find([left, top, width, height]: [i32; 4]) -> Option<(HWND, ShownApp)> {
    let area = RECT { left, top, right: left + width, bottom: top + height };
    let front = unsafe { GetForegroundWindow() };
    app_of(front).filter(|_| shares_center(area, front)).map(|app| (front, app)).or_else(|| {
        let window = unsafe { GetAncestor(WindowFromPoint(center(area)), GA_ROOT) };
        app_of(window).map(|app| (window, app))
    })
}

pub(crate) fn app_of(window: HWND) -> Option<ShownApp> {
    let mut process = owner(window);
    let mut name = name_of(process)?;
    if name == FRAME {
        process = framed(window, process)?;
        name = name_of(process)?;
    }
    let is_shell = SHELL.iter().any(|known| known.eq_ignore_ascii_case(&name));
    (!is_shell && process != std::process::id()).then_some(ShownApp { process, name })
}

fn name_of(process: u32) -> Option<String> {
    Some(program_of(process)?.file_stem()?.to_string_lossy().into_owned())
}

fn owner(window: HWND) -> u32 {
    let mut process = 0;
    unsafe { GetWindowThreadProcessId(window, Some(&mut process)) };
    process
}

fn framed(window: HWND, frame: u32) -> Option<u32> {
    let mut found = (frame, None);
    let _ = unsafe { EnumChildWindows(Some(window), Some(look), LPARAM(&raw mut found as isize)) };
    found.1
}

unsafe extern "system" fn look(window: HWND, found: LPARAM) -> BOOL {
    let (frame, inner) = unsafe { &mut *(found.0 as *mut (u32, Option<u32>)) };
    let process = owner(window);
    if process != *frame {
        *inner = Some(process);
    }
    inner.is_none().into()
}

fn shares_center(area: RECT, window: HWND) -> bool {
    let mut place = RECT::default();
    let is_known = unsafe { GetWindowRect(window, &mut place) }.is_ok();
    is_known && (contains(area, center(place)) || contains(place, center(area)))
}

fn center(area: RECT) -> POINT {
    POINT { x: area.left.midpoint(area.right), y: area.top.midpoint(area.bottom) }
}

fn contains(area: RECT, at: POINT) -> bool {
    (area.left..area.right).contains(&at.x) && (area.top..area.bottom).contains(&at.y)
}

#[cfg(test)]
mod tests {
    use super::{RECT, center, contains};

    #[test]
    fn a_center_lies_inside_its_area() {
        let area = RECT { left: -1920, top: 0, right: 0, bottom: 1080 };
        assert!(contains(area, center(area)));
        assert!(!contains(area, center(RECT { left: 0, top: 0, right: 1920, bottom: 1080 })));
    }
}
