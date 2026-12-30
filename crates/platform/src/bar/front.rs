use super::win_keys::OWN;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{INPUT, INPUT_0, INPUT_MOUSE, MOUSEINPUT, SendInput};
use windows::Win32::UI::WindowsAndMessaging::{
    GA_ROOTOWNER, GetAncestor, GetForegroundWindow, GetLastActivePopup, GetWindowThreadProcessId, IsIconic, IsWindowVisible, PostMessageW, SC_CLOSE,
    SC_MINIMIZE, SW_MINIMIZE, SW_RESTORE, SetForegroundWindow, ShowWindowAsync, WM_SYSCOMMAND,
};

pub fn front_window() -> isize {
    unsafe { GetForegroundWindow() }.0 as isize
}

pub fn front_app() -> isize {
    unsafe {
        let front = GetForegroundWindow();
        let owner = if front.is_invalid() { front } else { GetAncestor(front, GA_ROOTOWNER) };
        let owner = if owner.is_invalid() { front } else { owner };
        owner.0 as isize
    }
}

pub fn is_own(window: isize) -> bool {
    let mut process = 0;
    unsafe { GetWindowThreadProcessId(HWND(window as _), Some(&mut process)) };
    process == std::process::id()
}

pub fn is_minimized(window: isize) -> bool {
    unsafe { IsIconic(HWND(window as _)) }.as_bool()
}

pub fn minimize(window: isize) {
    if !command(window, SC_MINIMIZE) {
        let _ = unsafe { ShowWindowAsync(HWND(window as _), SW_MINIMIZE) };
    }
}

pub fn close(window: isize) {
    command(window, SC_CLOSE);
}

pub fn bring(window: isize) {
    let window = HWND(window as _);
    unsafe {
        if IsIconic(window).as_bool() {
            let _ = ShowWindowAsync(window, SW_RESTORE);
        }
        let popup = GetLastActivePopup(window);
        let target = if IsWindowVisible(popup).as_bool() { popup } else { window };
        take_input();
        let _ = SetForegroundWindow(target);
    }
}

fn take_input() {
    let still = MOUSEINPUT { dwExtraInfo: OWN, ..Default::default() };
    let input = INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: still } };
    unsafe { SendInput(&[input], size_of::<INPUT>() as i32) };
}

fn command(window: isize, command: u32) -> bool {
    let window = Some(HWND(window as _));
    unsafe { PostMessageW(window, WM_SYSCOMMAND, WPARAM(command as usize), LPARAM(0)) }.is_ok()
}
