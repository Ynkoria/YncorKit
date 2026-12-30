use super::Area;
use super::sweep::data;
use super::tray;
use crate::{folders, journal, safe_file};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::Duration;
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::UI::Shell::{ABM_GETSTATE, ABM_SETSTATE, ABS_AUTOHIDE, SHAppBarMessage};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GW_HWNDPREV, GetWindow, HWND_TOPMOST, SWP_ASYNCWINDOWPOS, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SetWindowPos,
};

const FILE_NAME: &str = "windows-taskbar";
const SHOWN_BEFORE: &str = "shown";
const TUCKED_BEFORE: &str = "tucked";
const LEAVING: &str = " leaving";
const LOOKS: usize = 20;
const PAUSE: Duration = Duration::from_millis(50);
const TUCKED: i32 = 12;
const MOST_ABOVE: usize = 400;

static TURN: Mutex<()> = Mutex::new(());
static IS_WANTED: AtomicBool = AtomicBool::new(false);

pub fn hide_windows_bar(is_wanted: bool) -> bool {
    IS_WANTED.store(is_wanted, Ordering::Release);
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    if IS_WANTED.load(Ordering::Acquire) { hold() } else { release() }
}

pub fn hide_windows_bar_again() {
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    if kept().is_some_and(|kept| !kept.is_leaving) {
        change(true);
        tray::set_shown(false);
    }
}

pub(super) fn keep_hidden() {
    if tray::is_any_shown() && !tray::is_peeking() && kept().is_some_and(|kept| !kept.is_leaving) {
        tray::hide_now();
    }
}

struct Kept {
    was_tucked: bool,
    is_leaving: bool,
}

fn kept() -> Option<Kept> {
    let content = fs::read_to_string(file()?).ok()?;
    Some(Kept { was_tucked: content.starts_with(TUCKED_BEFORE), is_leaving: content.ends_with(LEAVING) })
}

fn keep(was_tucked: bool, is_leaving: bool) -> bool {
    let before = if was_tucked { TUCKED_BEFORE } else { SHOWN_BEFORE };
    let content = format!("{before}{}", if is_leaving { LEAVING } else { "" });
    let Some(file) = file() else {
        return false;
    };
    safe_file::write(&file, &content)
        .inspect_err(|error| journal::note(format_args!("Could not remember the Windows taskbar: {error}")))
        .is_ok()
}

fn hold() -> bool {
    let was_tucked = kept().map_or_else(is_hiding, |kept| kept.was_tucked);
    if !keep(was_tucked, false) {
        return false;
    }
    let is_changed = is_hiding() || change(true);
    if !is_changed {
        release();
        return false;
    }
    if !tray::set_shown(false) {
        journal::note(format_args!("The Windows taskbar did not close"));
    }
    true
}

fn release() -> bool {
    let Some(kept) = kept() else {
        return true;
    };
    keep(kept.was_tucked, true);
    let is_changed = kept.was_tucked || change(false);
    let is_shown = tray::set_shown(true);
    if is_changed && is_shown && let Some(file) = file() {
        let _ = fs::remove_file(file);
    }
    is_changed && is_shown
}

fn file() -> Option<PathBuf> {
    Some(folders::app_data().ok()?.join(FILE_NAME))
}

fn state() -> u32 {
    unsafe { SHAppBarMessage(ABM_GETSTATE, &mut data(HWND::default())) as u32 }
}

fn is_hiding() -> bool {
    state() & ABS_AUTOHIDE != 0
}

fn change(hides: bool) -> bool {
    let Ok(bar) = (unsafe { FindWindowW(tray::MAIN, None) }) else {
        return false;
    };
    let mut data = data(bar);
    let state = if hides { state() | ABS_AUTOHIDE } else { state() & !ABS_AUTOHIDE };
    data.lParam = LPARAM(state as isize);
    unsafe { SHAppBarMessage(ABM_SETSTATE, &mut data) };
    for _ in 0..LOOKS {
        if is_hiding() == hides {
            return true;
        }
        thread::sleep(PAUSE);
    }
    journal::note(format_args!("The Windows taskbar did not change"));
    false
}

pub(super) fn stay_above(bar: isize, screen: Area) {
    let bar = HWND(bar as _);
    let is_tucked = |window: &HWND| tray::place_of(*window).is_some_and(|place| is_tucked(place, screen));
    let Some(other) = tray::trays().into_iter().find(is_tucked) else {
        return;
    };
    let mut above = unsafe { GetWindow(bar, GW_HWNDPREV) };
    for _ in 0..MOST_ABOVE {
        match above {
            Ok(window) if window == other => {
                let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS;
                let _ = unsafe { SetWindowPos(bar, Some(HWND_TOPMOST), 0, 0, 0, 0, flags) };
                return;
            }
            Ok(window) => above = unsafe { GetWindow(window, GW_HWNDPREV) },
            Err(_) => return,
        }
    }
}

fn is_tucked(place: Area, screen: Area) -> bool {
    let across = place.right().min(screen.right()) - place.left.max(screen.left);
    let down = place.bottom().min(screen.bottom()) - place.top.max(screen.top);
    across > 0 && place.bottom() >= screen.top && place.top <= screen.bottom() && down.min(across) <= TUCKED
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_bar_pushed_out_of_the_screen_is_tucked() {
        let screen = Area { left: 0, top: 0, width: 1920, height: 1080, corner: 0 };
        let bar = Area { left: 0, top: 1032, width: 1920, height: 48, corner: 0 };
        assert!(!is_tucked(bar, screen));
        assert!(is_tucked(Area { top: 1078, ..bar }, screen));
        assert!(is_tucked(Area { top: -46, ..bar }, screen));
        assert!(!is_tucked(Area { top: 1078, left: 1920, ..bar }, screen));
    }
}
