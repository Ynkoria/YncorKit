use super::Area;
use crate::Result;
use crate::overlay::frame_of;
use windows::Win32::Foundation::{COLORREF, HWND};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetWindowLongPtrW, HWND_BOTTOM, HWND_TOPMOST, IsZoomed, LWA_ALPHA, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOSIZE, SetLayeredWindowAttributes, SetWindowDisplayAffinity, SetWindowLongPtrW,
    SetWindowPos, WDA_EXCLUDEFROMCAPTURE, WDA_NONE, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_EX_TRANSPARENT,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Order {
    #[default]
    Above,
    Behind,
}

impl Order {
    fn window(self) -> HWND {
        if self == Self::Above { HWND_TOPMOST } else { HWND_BOTTOM }
    }
}

pub fn see_through(window: isize) {
    let window = HWND(window as _);
    unsafe {
        let style = GetWindowLongPtrW(window, GWL_EXSTYLE);
        let wanted = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW;
        SetWindowLongPtrW(window, GWL_EXSTYLE, style | wanted.0 as isize);
        let _ = SetLayeredWindowAttributes(window, COLORREF(0), 255, LWA_ALPHA);
    }
}

pub fn lay(window: isize, area: Area, order: Order) -> Result<()> {
    let window = HWND(window as _);
    for _ in 0..2 {
        let frame = frame_of(window)?;
        unsafe {
            SetWindowPos(
                window,
                Some(order.window()),
                area.left - frame.left,
                area.top - frame.top,
                area.width + frame.left + frame.right,
                area.height + frame.top + frame.bottom,
                SWP_NOACTIVATE,
            )?;
        }
    }
    Ok(())
}

pub fn lift(window: isize, order: Order) {
    let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
    let _ = unsafe { SetWindowPos(HWND(window as _), Some(order.window()), 0, 0, 0, 0, flags) };
}

pub fn show_in_recordings(window: isize, is_shown: bool) {
    let wanted = if is_shown { WDA_NONE } else { WDA_EXCLUDEFROMCAPTURE };
    let _ = unsafe { SetWindowDisplayAffinity(HWND(window as _), wanted) };
}

pub fn is_maximized(window: isize) -> bool {
    unsafe { IsZoomed(HWND(window as _)) }.as_bool()
}
