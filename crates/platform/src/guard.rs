use crate::process::Handle;
use crate::{Result, bar};
use std::io::Read;
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::Duration;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WAIT_OBJECT_0, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{
    GetExitCodeProcess, INFINITE, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE,
    SetProcessShutdownParameters,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetSystemMetrics, KillTimer, MSG,
    MsgWaitForMultipleObjects, PM_REMOVE, PeekMessageW, PostQuitMessage, QS_ALLINPUT, RegisterClassW,
    RegisterWindowMessageW, SM_SHUTTINGDOWN, SetTimer, WM_ENDSESSION, WM_QUIT, WM_TIMER, WNDCLASSW,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP,
};
use windows::core::{PCWSTR, w};

const CLASS: PCWSTR = w!("YncorKitGuard");
const FIRST_TO_CLOSE: u32 = 0x300;
const SETTLING: u32 = 1500;
const LAST_WORDS: Duration = Duration::from_secs(1);
const CRASHES: [u32; 12] = [
    0x8000_0003,
    0xC000_0005,
    0xC000_0006,
    0xC000_001D,
    0xC000_0094,
    0xC000_0096,
    0xC000_00FD,
    0xC000_0374,
    0xC000_0409,
    0xC000_041D,
    0xE06D_7363,
    NO_ANSWER,
];

pub const NO_ANSWER: u32 = 0xCFFF_FFFF;

pub const LEAVES: u8 = b'x';
pub const RETURNS: u8 = b'r';
pub const RETURNS_SAFELY: u8 = b's';

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Left,
    Returns,
    ReturnsSafely,
    Stopped,
    Crashed(u32),
}

pub fn watch(process: u32, words: impl Read + Send + 'static) -> End {
    let access = PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION;
    let Ok(process) = unsafe { OpenProcess(access, false, process) }.map(Handle) else {
        return End::Stopped;
    };
    let words = listen(words);
    let _ = unsafe { SetProcessShutdownParameters(FIRST_TO_CLOSE, 0) };
    let window = window().ok();
    crate::memory::release_unused();
    let has_ended = wait(&process);
    if let Some(window) = window {
        let _ = unsafe { DestroyWindow(window) };
    }
    if !has_ended || unsafe { GetSystemMetrics(SM_SHUTTINGDOWN) } != 0 {
        return End::Left;
    }
    let mut code = 0;
    let _ = unsafe { GetExitCodeProcess(process.0, &mut code) };
    end_of(code, words.recv_timeout(LAST_WORDS).ok().flatten())
}

fn end_of(code: u32, word: Option<u8>) -> End {
    match (word, code) {
        (Some(RETURNS), _) => End::Returns,
        (Some(RETURNS_SAFELY), _) => End::ReturnsSafely,
        (Some(_), _) | (None, 0) => End::Left,
        (None, code) if CRASHES.contains(&code) => End::Crashed(code),
        _ => End::Stopped,
    }
}

fn listen(mut words: impl Read + Send + 'static) -> Receiver<Option<u8>> {
    let (sender, receiver) = channel();
    thread::spawn(move || {
        let mut heard = Vec::new();
        let _ = words.read_to_end(&mut heard);
        let _ = sender.send(heard.first().copied());
    });
    receiver
}

fn wait(process: &Handle) -> bool {
    let mut message = MSG::default();
    loop {
        let woken = unsafe { MsgWaitForMultipleObjects(Some(&[process.0]), false, INFINITE, QS_ALLINPUT) };
        if woken == WAIT_OBJECT_0 {
            return true;
        }
        if woken.0 != WAIT_OBJECT_0.0 + 1 {
            return false;
        }
        while unsafe { PeekMessageW(&mut message, None, 0, 0, PM_REMOVE) }.as_bool() {
            if message.message == WM_QUIT {
                return false;
            }
            unsafe { DispatchMessageW(&message) };
        }
    }
}

fn window() -> Result<HWND> {
    unsafe {
        let module = GetModuleHandleW(None)?;
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(on_message),
            hInstance: module.into(),
            lpszClassName: CLASS,
            ..Default::default()
        });
        let style = WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        CreateWindowExW(style, CLASS, None, WS_POPUP, 0, 0, 0, 0, None, None, None, None)
    }
}

extern "system" fn on_message(window: HWND, message: u32, first: WPARAM, second: LPARAM) -> LRESULT {
    match message {
        WM_ENDSESSION if first.0 != 0 => {
            bar::hide_windows_bar(false);
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        WM_TIMER => {
            let _ = unsafe { KillTimer(Some(window), first.0) };
            bar::hide_windows_bar_again();
            LRESULT(0)
        }
        _ => {
            if message == unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) } {
                unsafe { SetTimer(Some(window), 1, SETTLING, None) };
            }
            unsafe { DefWindowProcW(window, message, first, second) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_failure_counts_as_a_crash() {
        assert_eq!(end_of(0, None), End::Left);
        assert_eq!(end_of(0, Some(LEAVES)), End::Left);
        assert_eq!(end_of(0xC000_0005, Some(LEAVES)), End::Left);
        assert_eq!(end_of(0, Some(RETURNS)), End::Returns);
        assert_eq!(end_of(1, None), End::Stopped);
        assert_eq!(end_of(0, Some(RETURNS_SAFELY)), End::ReturnsSafely);
        assert_eq!(end_of(0xC000_013A, None), End::Stopped);
        assert_eq!(end_of(0xC000_0142, None), End::Stopped);
        assert_eq!(end_of(0xC000_0409, None), End::Crashed(0xC000_0409));
    }

    #[test]
    fn the_end_of_another_program_is_seen() {
        let program = std::env::var_os("ComSpec").unwrap_or_default();
        let child = std::process::Command::new(program).args(["/c", "exit 7"]).spawn();
        let Ok(child) = child else {
            return;
        };
        assert_eq!(watch(child.id(), std::io::empty()), End::Stopped);
    }
}
