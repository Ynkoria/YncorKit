use super::{Signal, TrayTexts};
use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
    Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, LoadIconW, MF_STRING, PostMessageW,
    SetForegroundWindow, TPM_NONOTIFY, TPM_RETURNCMD, TrackPopupMenu, WM_NULL,
};
use windows::core::{HSTRING, PCWSTR};

const APP_ICON: PCWSTR = PCWSTR(1 as *const u16);
const OPEN: usize = 1;
const QUIT: usize = 2;
const CLOSE_BAR: usize = 3;
const REOPEN_SAFELY: usize = 4;

pub fn show(window: HWND, message: u32, texts: &TrayTexts) {
    let mut data = icon(window);
    data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    data.uCallbackMessage = message;
    if let Ok(module) = unsafe { GetModuleHandleW(None) } {
        data.hIcon = unsafe { LoadIconW(Some(module.into()), APP_ICON) }.unwrap_or_default();
    }
    write(&mut data.szTip, &texts.name);
    let _ = unsafe { Shell_NotifyIconW(NIM_ADD, &data) };
}

pub fn notify(window: HWND, heading: &str, text: &str) {
    let mut data = icon(window);
    data.uFlags = NIF_INFO;
    write(&mut data.szInfoTitle, heading);
    write(&mut data.szInfo, text);
    let _ = unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) };
}

fn write(place: &mut [u16], text: &str) {
    let last = place.len() - 1;
    for (place, letter) in place[..last].iter_mut().zip(text.encode_utf16()) {
        *place = letter;
    }
}

pub fn hide(window: HWND) {
    let _ = unsafe { Shell_NotifyIconW(NIM_DELETE, &icon(window)) };
}

fn icon(window: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: window,
        uID: 1,
        ..Default::default()
    }
}

pub fn choose(window: HWND, texts: &TrayTexts) -> Option<Signal> {
    let mut point = POINT::default();
    let chosen = unsafe {
        let menu = CreatePopupMenu().ok()?;
        let _ = AppendMenuW(menu, MF_STRING, OPEN, &HSTRING::from(&texts.open));
        if let Some(text) = &texts.close_bar {
            let _ = AppendMenuW(menu, MF_STRING, CLOSE_BAR, &HSTRING::from(text));
        }
        if let Some(text) = &texts.safe_mode {
            let _ = AppendMenuW(menu, MF_STRING, REOPEN_SAFELY, &HSTRING::from(text));
        }
        let _ = AppendMenuW(menu, MF_STRING, QUIT, &HSTRING::from(&texts.quit));
        let _ = GetCursorPos(&mut point);
        let _ = SetForegroundWindow(window);
        let flags = TPM_RETURNCMD | TPM_NONOTIFY;
        let chosen = TrackPopupMenu(menu, flags, point.x, point.y, None, window, None);
        let _ = PostMessageW(Some(window), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);
        chosen.0 as usize
    };
    match chosen {
        OPEN => Some(Signal::Show),
        QUIT => Some(Signal::Quit),
        CLOSE_BAR => Some(Signal::CloseBar),
        REOPEN_SAFELY => Some(Signal::ReopenSafely),
        _ => None,
    }
}
