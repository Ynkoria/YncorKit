use std::cell::RefCell;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    CallWindowProcW, DefWindowProcW, GWL_EXSTYLE, GWLP_WNDPROC, GetWindowLongPtrW, MA_NOACTIVATE, SetWindowLongPtrW,
    WM_MOUSEACTIVATE, WM_NCDESTROY, WNDPROC, WS_EX_NOACTIVATE,
};

thread_local! {
    static CALM: RefCell<Vec<(isize, isize)>> = const { RefCell::new(Vec::new()) };
}

pub fn never_takes_focus(window: isize) {
    if first_of(window).is_some() {
        return;
    }
    let target = HWND(window as _);
    unsafe {
        let style = GetWindowLongPtrW(target, GWL_EXSTYLE);
        SetWindowLongPtrW(target, GWL_EXSTYLE, style | WS_EX_NOACTIVATE.0 as isize);
        let first = GetWindowLongPtrW(target, GWLP_WNDPROC);
        if first == 0 {
            return;
        }
        CALM.with_borrow_mut(|calm| calm.push((window, first)));
        SetWindowLongPtrW(target, GWLP_WNDPROC, on_message as *const () as isize);
    }
}

fn first_of(window: isize) -> Option<isize> {
    CALM.try_with(|calm| Some(calm.try_borrow().ok()?.iter().find(|(known, _)| *known == window)?.1)).ok()?
}

unsafe extern "system" fn on_message(window: HWND, message: u32, first: WPARAM, second: LPARAM) -> LRESULT {
    if message == WM_MOUSEACTIVATE {
        return LRESULT(MA_NOACTIVATE as isize);
    }
    let Some(known) = first_of(window.0 as isize) else {
        return unsafe { DefWindowProcW(window, message, first, second) };
    };
    if message == WM_NCDESTROY {
        CALM.with_borrow_mut(|calm| calm.retain(|(calm, _)| *calm != window.0 as isize));
    }
    unsafe { CallWindowProcW(std::mem::transmute::<isize, WNDPROC>(known), window, message, first, second) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, SendMessageW, WINDOW_EX_STYLE, WM_SETTEXT, WS_POPUP, GetWindowTextLengthW,
    };
    use windows::core::w;

    #[test]
    fn a_press_on_the_bar_leaves_the_front_app_in_front() {
        unsafe {
            let style = WINDOW_EX_STYLE::default();
            let window = CreateWindowExW(style, w!("STATIC"), None, WS_POPUP, 0, 0, 0, 0, None, None, None, None);
            let window = window.unwrap_or_default();
            never_takes_focus(window.0 as isize);
            let answer = SendMessageW(window, WM_MOUSEACTIVATE, None, None);
            assert_eq!(answer.0, MA_NOACTIVATE as isize);
            assert_ne!(GetWindowLongPtrW(window, GWL_EXSTYLE) as u32 & WS_EX_NOACTIVATE.0, 0);
            let text = w!("bar");
            SendMessageW(window, WM_SETTEXT, None, Some(LPARAM(text.0 as isize)));
            assert_eq!(GetWindowTextLengthW(window), 3);
            let _ = DestroyWindow(window);
            assert_eq!(first_of(window.0 as isize), None);
        }
    }
}
