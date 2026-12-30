use super::Area;
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, FindWindowW, GetClassNameW, GetForegroundWindow, GetWindowRect, GetWindowThreadProcessId,
    IsWindowVisible, SW_HIDE, SW_SHOWNA, ShowWindowAsync,
};
use windows::core::{PCWSTR, w};

pub const MAIN: PCWSTR = w!("Shell_TrayWnd");
const OTHER: PCWSTR = w!("Shell_SecondaryTrayWnd");
const TRAYS: [&str; 2] = ["Shell_TrayWnd", "Shell_SecondaryTrayWnd"];
const POPUPS: [&str; 3] =
    ["TopLevelWindowForOverflowXamlIsland", "NotifyIconOverflowWindow", "XamlExplorerHostIslandWindow"];
const LOOKS: usize = 24;
const CALM: usize = 4;
const PAUSE: Duration = Duration::from_millis(50);
const PEEK: Duration = Duration::from_millis(1500);

static PEEKING: Mutex<Option<Instant>> = Mutex::new(None);

pub fn trays() -> Vec<HWND> {
    let main = unsafe { FindWindowW(MAIN, None) }.ok();
    let mut found: Vec<_> = main.into_iter().collect();
    let mut last = None;
    while let Ok(other) = unsafe { FindWindowExW(None, last, OTHER, None) } {
        found.push(other);
        last = Some(other);
    }
    found
}

pub fn place_of(window: HWND) -> Option<Area> {
    let mut place = RECT::default();
    unsafe { GetWindowRect(window, &mut place) }.ok()?;
    Some(Area::of(place))
}

pub fn is_tray(window: HWND) -> bool {
    TRAYS.contains(&class_of(window).as_str())
}

pub fn is_popup(window: HWND) -> bool {
    POPUPS.contains(&class_of(window).as_str())
}

pub fn thread_of_tray() -> Option<(u32, u32)> {
    let tray = unsafe { FindWindowW(MAIN, None) }.ok()?;
    let mut process = 0;
    let thread = unsafe { GetWindowThreadProcessId(tray, Some(&mut process)) };
    (thread != 0).then_some((process, thread))
}

pub fn is_any_shown() -> bool {
    trays().into_iter().any(is_shown)
}

pub fn set_shown(wanted: bool) -> bool {
    let mut calm = 0;
    for _ in 0..LOOKS {
        let wrong: Vec<_> = trays().into_iter().filter(|tray| is_shown(*tray) != wanted).collect();
        calm = if wrong.is_empty() { calm + 1 } else { 0 };
        if calm >= CALM {
            return true;
        }
        wrong.into_iter().for_each(|tray| turn(tray, wanted));
        thread::sleep(PAUSE);
    }
    false
}

pub fn hide_now() {
    trays().into_iter().filter(|tray| is_shown(*tray)).for_each(|tray| turn(tray, false));
}

pub fn peek() {
    *PEEKING.lock().unwrap_or_else(PoisonError::into_inner) = Some(Instant::now());
    trays().into_iter().for_each(|tray| turn(tray, true));
}

pub fn is_peeking() -> bool {
    let mut peeking = PEEKING.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(started) = *peeking else {
        return false;
    };
    let front = class_of(unsafe { GetForegroundWindow() });
    let is_used = TRAYS.contains(&front.as_str()) || POPUPS.contains(&front.as_str());
    if started.elapsed() > PEEK && !is_used {
        *peeking = None;
    }
    peeking.is_some()
}

fn is_shown(tray: HWND) -> bool {
    unsafe { IsWindowVisible(tray) }.as_bool()
}

fn turn(tray: HWND, is_shown: bool) {
    let command = if is_shown { SW_SHOWNA } else { SW_HIDE };
    let _ = unsafe { ShowWindowAsync(tray, command) };
}

fn class_of(window: HWND) -> String {
    let mut name = [0; 64];
    let length = unsafe { GetClassNameW(window, &mut name) }.max(0) as usize;
    String::from_utf16_lossy(&name[..length])
}
