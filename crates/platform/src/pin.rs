use crate::registry::number;
use crate::screen::{area_at, work_area_at};
use crate::shortcut::ScreenPoint;
use crate::Result;
use std::cell::RefCell;
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::System::Registry::HKEY_CURRENT_USER;
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    EVENT_SYSTEM_FOREGROUND, FindWindowExW, FindWindowW, GWL_EXSTYLE, GetClassNameW, GetClientRect,
    GetForegroundWindow, GetWindowLongPtrW, GetWindowRect, HWND_TOPMOST, IsWindowVisible, IsZoomed,
    SW_HIDE, SWP_NOACTIVATE, SWP_NOSIZE, SWP_SHOWWINDOW, SetWindowLongPtrW, SetWindowPos,
    ShowWindow, WINEVENT_OUTOFCONTEXT, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WindowFromPoint,
};
use windows::core::{PCWSTR, w};

const TASKBAR: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced";
const WIDTHS: [f32; 2] = [308., 124.];
const SPACE: f32 = 8.;
const WIDGETS: f32 = 170.;
const FAR: f32 = 24.;
pub(crate) const DESKTOP: [&str; 3] = ["Progman", "WorkerW", "Shell_TrayWnd"];

thread_local! {
    static CHANGED: RefCell<Vec<(isize, Box<dyn Fn()>)>> = const { RefCell::new(Vec::new()) };
}

pub struct FrontWatch(HWINEVENTHOOK);

impl FrontWatch {
    pub fn start(changed: impl Fn() + 'static) -> Self {
        let event = EVENT_SYSTEM_FOREGROUND;
        let hook = unsafe {
            SetWinEventHook(event, event, None, Some(front_changed), 0, 0, WINEVENT_OUTOFCONTEXT)
        };
        CHANGED.with_borrow_mut(|all| all.push((hook.0 as isize, Box::new(changed))));
        Self(hook)
    }
}

impl Drop for FrontWatch {
    fn drop(&mut self) {
        let _ = unsafe { UnhookWinEvent(self.0) };
        CHANGED.with_borrow_mut(|all| all.retain(|(hook, _)| *hook != self.0.0 as isize));
    }
}

unsafe extern "system" fn front_changed(
    hook: HWINEVENTHOOK,
    _: u32,
    _: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    CHANGED.with(|all| {
        let Ok(all) = all.try_borrow() else {
            return;
        };
        for (_, changed) in all.iter().filter(|(id, _)| *id == hook.0 as isize) {
            changed();
        }
    });
}

pub fn keep_focus_elsewhere(window: isize) {
    let window = HWND(window as _);
    unsafe {
        let style = GetWindowLongPtrW(window, GWL_EXSTYLE);
        let wanted = (WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW).0 as isize;
        SetWindowLongPtrW(window, GWL_EXSTYLE, style | wanted);
    }
}

pub fn hold_on_taskbar(window: isize) -> Result<bool> {
    let window = HWND(window as _);
    let Some(place) = taskbar_place() else {
        let _ = unsafe { ShowWindow(window, SW_HIDE) };
        return Ok(false);
    };
    let (mut known, mut content) = (RECT::default(), RECT::default());
    unsafe {
        GetWindowRect(window, &mut known)?;
        GetClientRect(window, &mut content)?;
    }
    let middle = POINT { x: (place.left + place.right) / 2, y: (place.top + place.bottom) / 2 };
    let is_seen = unsafe { IsWindowVisible(window).as_bool() && WindowFromPoint(middle) == window };
    let place = with_frame(place, known, content);
    if known != place || !is_seen {
        let (width, height) = (place.right - place.left, place.bottom - place.top);
        let flags = SWP_NOACTIVATE | SWP_SHOWWINDOW;
        unsafe {
            SetWindowPos(window, Some(HWND_TOPMOST), place.left, place.top, width, height, flags)?;
        }
    }
    Ok(true)
}

fn with_frame(place: RECT, window: RECT, content: RECT) -> RECT {
    let sides = (window.right - window.left - content.right).max(0) / 2;
    let below = (window.bottom - window.top - content.bottom).max(0);
    RECT {
        left: place.left - sides,
        top: place.top,
        right: place.right + sides,
        bottom: place.bottom + below,
    }
}

fn taskbar_place() -> Option<RECT> {
    let bar = unsafe { FindWindowW(w!("Shell_TrayWnd"), None) }.ok()?;
    let area = place_of(bar)?;
    let middle = ScreenPoint { x: (area.left + area.right) / 2, y: (area.top + area.bottom) / 2 };
    let (screen, _) = area_at(middle).ok()?;
    let seen = area.bottom.min(screen.bottom) - area.top.max(screen.top);
    let is_shown = unsafe { IsWindowVisible(bar) }.as_bool() && seen * 2 > area.bottom - area.top;
    if !is_shown || is_covered(screen) {
        return None;
    }
    let scale = unsafe { GetDpiForWindow(bar) } as f32 / 96.;
    let clock = child(bar, w!("TrayNotifyWnd")).map_or(area.right, |place| place.left);
    let apps = child(bar, w!("ReBarWindow32")).map_or(area.left, |place| place.right);
    let starts_left = number(HKEY_CURRENT_USER, TASKBAR, "TaskbarAl") == Some(0);
    let has_widgets = number(HKEY_CURRENT_USER, TASKBAR, "TaskbarDa") != Some(0);
    let taken = if starts_left && has_widgets { WIDGETS } else { 0. };
    fit(area, apps, clock, taken, scale)
}

fn fit(bar: RECT, apps: i32, clock: i32, taken: f32, scale: f32) -> Option<RECT> {
    let length = |value: f32| (value * scale).round() as i32;
    let right = clock - length(SPACE + taken);
    let room = right - apps - length(SPACE);
    let width = WIDTHS.map(length).into_iter().find(|width| *width <= room)?;
    Some(RECT { left: right - width, top: bar.top, right, bottom: bar.bottom })
}

fn child(bar: HWND, class: PCWSTR) -> Option<RECT> {
    let window = unsafe { FindWindowExW(Some(bar), None, class, None) }.ok()?;
    place_of(window).filter(|place| place.right > place.left)
}

fn place_of(window: HWND) -> Option<RECT> {
    let mut place = RECT::default();
    unsafe { GetWindowRect(window, &mut place) }.ok()?;
    Some(place)
}

fn is_covered(screen: RECT) -> bool {
    let front = unsafe { GetForegroundWindow() };
    let mut name = [0; 64];
    let length = unsafe { GetClassNameW(front, &mut name) } as usize;
    let name = String::from_utf16_lossy(&name[..length]);
    if DESKTOP.contains(&name.as_str()) || unsafe { IsZoomed(front) }.as_bool() {
        return false;
    }
    place_of(front).is_some_and(|place| {
        place.left <= screen.left
            && place.top <= screen.top
            && place.right >= screen.right
            && place.bottom >= screen.bottom
    })
}

pub fn put_on_screen(window: isize, at: Option<[i32; 2]>, size: [f32; 2], start: ScreenPoint) -> Result<()> {
    let near = at.map_or(start, |[x, y]| ScreenPoint { x, y });
    let (area, scale) = work_area_at(near)?;
    let [width, height] = size.map(|length| (length * scale).round() as i32);
    let away = (FAR * scale).round() as i32;
    let [left, top] = at.unwrap_or([area.right - width - away, area.bottom - height - away]);
    let left = left.min(area.right - width).max(area.left);
    let top = top.min(area.bottom - height).max(area.top);
    let flags = SWP_NOACTIVATE | SWP_SHOWWINDOW;
    unsafe {
        SetWindowPos(HWND(window as _), Some(HWND_TOPMOST), left, top, width, height, flags)?;
    }
    Ok(())
}

pub fn move_to(window: isize, [left, top]: [i32; 2]) -> Result<()> {
    let flags = SWP_NOACTIVATE | SWP_NOSIZE;
    unsafe { SetWindowPos(HWND(window as _), Some(HWND_TOPMOST), left, top, 0, 0, flags) }
}

pub fn corner_of(window: isize) -> Option<[i32; 2]> {
    place_of(HWND(window as _)).map(|place| [place.left, place.top])
}

#[cfg(test)]
mod tests {
    use super::*;

    const BAR: RECT = RECT { left: 0, top: 1032, right: 1920, bottom: 1080 };

    #[test]
    fn the_player_stays_between_the_apps_and_the_clock() {
        let wide = fit(BAR, 1049, 1715, 0., 1.);
        assert_eq!(wide, Some(RECT { left: 1399, top: 1032, right: 1707, bottom: 1080 }));
        let narrow = fit(BAR, 1500, 1715, 0., 1.).map(|place| place.right - place.left);
        assert_eq!(narrow, Some(124));
        assert_eq!(fit(BAR, 1650, 1715, 0., 1.), None);
    }

    #[test]
    fn the_unseen_frame_is_added_around_the_place() {
        let window = RECT { left: 0, top: 0, right: 316, bottom: 48 };
        let content = RECT { left: 0, top: 0, right: 300, bottom: 40 };
        let place = RECT { left: 1407, top: 1036, right: 1707, bottom: 1076 };
        let wanted = RECT { left: 1399, top: 1036, right: 1715, bottom: 1084 };
        assert_eq!(with_frame(place, window, content), wanted);
    }

    #[test]
    fn a_larger_scale_and_widgets_are_counted() {
        let place = fit(BAR, 400, 1700, WIDGETS, 1.5);
        assert_eq!(place.map(|place| (place.left, place.right)), Some((971, 1433)));
    }
}
