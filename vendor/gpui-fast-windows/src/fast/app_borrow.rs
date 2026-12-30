// Modified by Longbridge for gpui-fast.
// Modified by YNCOR for YncorKit.
//! Defers GPUI event handling while the app's `AppCell` is borrowed.
//!
//! Some synchronous OS calls pump the thread's message queue while GPUI
//! still holds a borrow of the app: WebView2 creation
//! (`webview2_com::wait_with_pump`), `Command::spawn`. A `WM_GPUI_*`
//! message whose handler calls into the app (a foreground task's
//! `AsyncApp::update`, a platform callback) would panic there on the second
//! `AppCell::borrow_mut`.
//!
//! Such a message is consumed and queued here instead. Re-posting it from the
//! handler would not work: a nested pump that keeps dispatching delivers the
//! copy while the app is still borrowed, and spins. The queue is drained,
//! oldest first, by calling the handlers directly as soon as a message is
//! handled with the app no longer borrowed:
//!
//! - after each message the platform's own loop dispatches;
//! - before any later `WM_GPUI_*` message, so a newer event never overtakes
//!   a deferred one;
//! - on a timer on the platform window, armed while the queue is not empty,
//!   so OS modal loops (window move and resize, menus, `MessageBox`), which
//!   dispatch messages without returning to the platform's loop, drain it as
//!   well.
//!
//! `WM_GPUI_CLOSE_ONE_WINDOW` and `WM_GPUI_GPU_DEVICE_LOST` only touch
//! platform state, never the app, so they are handled at once even while the
//! app is borrowed.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;

use gpui_util::ResultExt;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};

use crate::{
    WM_GPUI_DOCK_MENU_ACTION, WM_GPUI_KEYBOARD_LAYOUT_CHANGED,
    WM_GPUI_TASK_DISPATCHED_ON_MAIN_THREAD,
};

/// `WM_TIMER` id, on the platform window, of the timer that drains the queue.
pub(crate) const DEFERRED_EVENTS_TIMER_ID: usize = 1;

/// How often the timer retries while the app stays borrowed, in milliseconds.
const RETRY_MS: u32 = 10;

thread_local! {
    // Every `WM_GPUI_*` message is handled on the platform's thread.
    static DEFERRED: RefCell<VecDeque<(u32, LPARAM)>> = const { RefCell::new(VecDeque::new()) };
    static TIMER_ARMED: Cell<bool> = const { Cell::new(false) };
}

/// Whether handling `message` calls into the app.
fn calls_into_app(message: u32) -> bool {
    matches!(
        message,
        WM_GPUI_TASK_DISPATCHED_ON_MAIN_THREAD
            | WM_GPUI_DOCK_MENU_ACTION
            | WM_GPUI_KEYBOARD_LAYOUT_CHANGED
    )
}

/// Queues `message` when its handler calls into the app and the app is
/// borrowed. Returns whether it did; the caller then returns `Some(0)`
/// without handling the message.
pub(crate) fn defer_while_app_borrowed(
    platform_window: HWND,
    message: u32,
    _wparam: WPARAM,
    lparam: LPARAM,
) -> bool {
    if !calls_into_app(message) || !gpui::app_is_borrowed() {
        return false;
    }
    DEFERRED.with_borrow_mut(|queue| queue.push_back((message, lparam)));
    if !TIMER_ARMED.replace(true) {
        // SAFETY: `platform_window` is the platform's live window, owned by
        // this thread.
        if unsafe {
            SetTimer(
                Some(platform_window),
                DEFERRED_EVENTS_TIMER_ID,
                RETRY_MS,
                None,
            )
        } == 0
        {
            TIMER_ARMED.set(false);
            yncorkit_base::log::error!(
                "unable to arm the deferred GPUI events timer: {}",
                std::io::Error::last_os_error()
            );
        }
    }
    true
}

/// The oldest deferred message, once the app can be updated again. Stops the
/// timer when the queue is empty.
pub(crate) fn next_deferred(platform_window: HWND) -> Option<(u32, LPARAM)> {
    if DEFERRED.with_borrow(VecDeque::is_empty) {
        if TIMER_ARMED.replace(false) {
            // SAFETY: as in `defer_while_app_borrowed`.
            unsafe { KillTimer(Some(platform_window), DEFERRED_EVENTS_TIMER_ID) }.log_err();
        }
        return None;
    }
    if gpui::app_is_borrowed() {
        return None;
    }
    DEFERRED.with_borrow_mut(VecDeque::pop_front)
}

/// Validates and handles a GPUI event after draining any older deferred work.
pub(crate) fn handle_event(
    platform: &crate::platform::WindowsPlatformInner,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> Option<isize> {
    if wparam.0 != platform.validation_number {
        yncorkit_base::log::error!("Wrong validation number while processing message: {message}");
        return None;
    }
    let platform_window = platform.dispatcher.platform_window_handle.as_raw();
    if defer_while_app_borrowed(platform_window, message, wparam, lparam) {
        return Some(0);
    }
    drain(platform);
    platform.fast_dispatch_gpui_event(message, lparam)
}

/// Validates and handles a GPUI event at once, for messages whose `lparam` does not outlive
/// the call (zed#67885's `WM_GPUI_GPU_DEVICE_LOST` carries a borrowed session snapshot).
pub(crate) fn handle_now(
    platform: &crate::platform::WindowsPlatformInner,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> Option<isize> {
    if wparam.0 != platform.validation_number {
        yncorkit_base::log::error!("Wrong validation number while processing message: {message}");
        return None;
    }
    platform.fast_dispatch_gpui_event(message, lparam)
}

/// Handles only the timer owned by the deferred event queue.
pub(crate) fn handle_timer(
    platform: &crate::platform::WindowsPlatformInner,
    wparam: WPARAM,
) -> Option<isize> {
    if wparam.0 != DEFERRED_EVENTS_TIMER_ID {
        return None;
    }
    drain(platform);
    Some(0)
}

/// Handles deferred events oldest first, until the queue empties or the app is borrowed again.
pub(crate) fn drain(platform: &crate::platform::WindowsPlatformInner) {
    let platform_window = platform.dispatcher.platform_window_handle.as_raw();
    while let Some((message, lparam)) = next_deferred(platform_window) {
        platform.fast_dispatch_gpui_event(message, lparam);
    }
}

