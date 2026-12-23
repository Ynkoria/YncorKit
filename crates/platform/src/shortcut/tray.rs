use super::{Signal, TrayTexts};
use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, LoadIconW, MF_STRING, PostMessageW,
    SetForegroundWindow, TPM_NONOTIFY, TPM_RETURNCMD, TrackPopupMenu, WM_NULL,
};
use windows::core::{HSTRING, PCWSTR};

const APP_ICON: PCWSTR = PCWSTR(1 as *const u16);
const OPEN: usize = 1;
const QUIT: usize = 2;

pub fn show(window: HWND, message: u32, texts: &TrayTexts) {
    let mut data = icon(window);
    data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    data.uCallbackMessage = message;
    if let Ok(module) = unsafe { GetModuleHandleW(None) } {
        data.hIcon = unsafe { LoadIconW(Some(module.into()), APP_ICON) }.unwrap_or_default();
    }
    let last = data.szTip.len() - 1;
    for (place, letter) in data.szTip[..last].iter_mut().zip(texts.name.encode_utf16()) {
        *place = letter;
    }
    let _ = unsafe { Shell_NotifyIconW(NIM_ADD, &data) };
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
        _ => None,
    }
}
