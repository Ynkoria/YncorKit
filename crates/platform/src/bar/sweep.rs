use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Shell::{ABE_BOTTOM, ABM_NEW, ABM_QUERYPOS, ABM_REMOVE, ABM_SETPOS, APPBARDATA, SHAppBarMessage};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, WM_APP, WS_EX_TOOLWINDOW, WS_POPUP,
};
use windows::core::w;

pub fn sweep() {
    unsafe {
        let window = CreateWindowExW(
            WS_EX_TOOLWINDOW, w!("Static"), None, WS_POPUP, 0, 0, 0, 0, None, None, None, None,
        );
        let Ok(window) = window else {
            return;
        };
        let mut data = data(window);
        data.uCallbackMessage = WM_APP;
        if SHAppBarMessage(ABM_NEW, &mut data) != 0 {
            data.uEdge = ABE_BOTTOM;
            SHAppBarMessage(ABM_QUERYPOS, &mut data);
            data.rc.top = data.rc.bottom;
            SHAppBarMessage(ABM_SETPOS, &mut data);
            SHAppBarMessage(ABM_REMOVE, &mut data);
        }
        let _ = DestroyWindow(window);
    }
}

pub(super) fn data(window: HWND) -> APPBARDATA {
    APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, hWnd: window, ..Default::default() }
}
