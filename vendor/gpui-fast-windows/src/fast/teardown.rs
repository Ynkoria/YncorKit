// Modified by Longbridge for gpui-fast.
// Modified by YNCOR for YncorKit.
//! Window teardown after the HWND is gone.
//!
//! Closing a window from its title bar runs `DefWindowProc` → `DestroyWindow`
//! before GPUI drops the `WindowsWindow`. Upstream's `Drop` and deferred
//! teardown then call `ShowWindowAsync`, `RevokeDragDrop` and `DestroyWindow`
//! on a handle that no longer exists, and `mouse_position` calls
//! `ScreenToClient` on it, each logging `ERROR_INVALID_WINDOW_HANDLE`.
//! We record when `WM_DESTROY` arrives, revoke the drop target while the
//! handle is still valid, and skip the calls that would run on a dead handle.
//!
//! The drop target is revoked once: removing a window from GPUI revokes it in
//! the deferred teardown right before `DestroyWindow`, whose `WM_DESTROY`
//! would otherwise revoke it again and log `DRAGDROP_E_NOTREGISTERED`.
//!
//! The HWND can also be destroyed while GPUI still holds the window and uses
//! it: `DestroyWindow` called from outside GPUI, or the destruction of an
//! owner window, during a frame or a window update. GPUI removes the window
//! only on a later turn. Once `WM_DESTROY` runs, the in-flight frame skips
//! presentation and its IME update, popup work stops, and queued fullscreen
//! changes are skipped. Bounds queries use the placement saved at teardown.

use std::{cell::Cell, future::Future, rc::Rc};

use gpui::{Scene, Task};
use gpui_util::ResultExt;
use windows::Win32::{
    Foundation::{ERROR_INVALID_WINDOW_HANDLE, HWND, POINT},
    Graphics::Gdi::ScreenToClient,
    System::Ole::RevokeDragDrop,
    UI::{
        Input::Ime::{HIMC, ImmAssociateContextEx},
        WindowsAndMessaging::{GetWindowPlacement, WINDOWPLACEMENT},
    },
};

use crate::{WindowsWindow, WindowsWindowInner};

/// The VSync worker can still see a tracked HWND after DestroyWindow returns.
/// Even a successful IsWindow check cannot keep it alive through the next call.
pub(crate) fn ignore_closed_window(error: windows::core::Error) -> windows::core::Result<()> {
    if error.code() == ERROR_INVALID_WINDOW_HANDLE.to_hresult() {
        Ok(())
    } else {
        Err(error)
    }
}

/// How far a window's teardown has gone.
#[derive(Default)]
pub(crate) struct Teardown {
    /// `WM_DESTROY` has been handled.
    destroyed: Cell<bool>,
    /// The window's drop target has been revoked.
    drop_target_revoked: Cell<bool>,
    /// The window's placement when `WM_DESTROY` arrived.
    placement: Cell<WINDOWPLACEMENT>,
}

impl Teardown {
    /// The HWND has been destroyed and must not be used any more.
    pub(crate) fn destroyed(&self) -> bool {
        self.destroyed.get()
    }
}

/// The HWND can still receive WM_SIZE and WM_MOVE after GPUI removes
/// the window and before the deferred DestroyWindow runs.
pub(crate) fn clear_bounds_callbacks(callbacks: &crate::window::Callbacks) {
    callbacks.resize.take();
    callbacks.moved.take();
}

/// Called from `WM_DESTROY`, while the handle is still valid.
pub(crate) fn on_destroy(teardown: &Teardown, hwnd: HWND) {
    let mut placement = WINDOWPLACEMENT {
        length: std::mem::size_of::<WINDOWPLACEMENT>() as u32,
        ..Default::default()
    };
    if unsafe { GetWindowPlacement(hwnd, &mut placement) }
        .log_err()
        .is_some()
    {
        teardown.placement.set(placement);
    }
    teardown.destroyed.set(true);
    crate::fast::popup_host::destroyed(hwnd);
    revoke_drop_target(teardown, hwnd);
}

/// Revokes `hwnd`'s drop target, unless it already was.
pub(crate) fn revoke_drop_target(teardown: &Teardown, hwnd: HWND) {
    if !teardown.drop_target_revoked.replace(true) {
        unsafe { RevokeDragDrop(hwnd).log_err() };
    }
}

/// Converts `point` to client coordinates. After `WM_DESTROY` there is no
/// client area, so `point` is left in screen coordinates.
pub(crate) fn to_client(teardown: &Teardown, hwnd: HWND, point: &mut POINT) {
    if !teardown.destroyed() {
        unsafe { ScreenToClient(hwnd, point).ok().log_err() };
    }
}

/// Forwarded to by `WindowsWindow::draw`.
pub(crate) fn draw(window: &WindowsWindow, scene: &Scene) {
    if window.state.fast_teardown.destroyed() {
        return;
    }
    window
        .state
        .renderer
        .borrow_mut()
        .draw(scene, window.state.background_appearance.get())
        .log_err();
    crate::fast::frame_schedule::schedule_frame(window);
}

/// The frame callback can destroy the HWND before the IME state is updated.
pub(crate) fn update_ime_enabled(window: &WindowsWindowInner, hwnd: HWND) {
    if !window.state.fast_teardown.destroyed() {
        window.update_ime_enabled(hwnd);
    }
}

/// Querying text-input eligibility can itself destroy the HWND.
pub(crate) fn should_update_ime(window: &WindowsWindowInner, enabled: bool) -> bool {
    !window.state.fast_teardown.destroyed() && enabled != window.state.ime_enabled.get()
}

/// Completing the IME composition can dispatch text input that destroys the HWND.
pub(crate) fn disassociate_ime(window: &WindowsWindowInner, hwnd: HWND) {
    if !window.state.fast_teardown.destroyed() {
        unsafe { ImmAssociateContextEx(hwnd, HIMC::default(), 0) }
            .ok()
            .log_err();
    }
}

/// `GetWindowPlacement`, for `WindowsWindowState::calculate_window_bounds`.
/// After `WM_DESTROY` it gives the placement the window had then, so GPUI
/// still takes its restore bounds and whether it was maximized from it.
///
/// # Safety
///
/// As `GetWindowPlacement`'s.
pub(crate) unsafe fn window_placement(
    teardown: &Teardown,
    hwnd: HWND,
    placement: &mut WINDOWPLACEMENT,
) -> windows::core::Result<()> {
    if teardown.destroyed() {
        *placement = teardown.placement.get();
        return Ok(());
    }
    unsafe { GetWindowPlacement(hwnd, placement) }
}

/// Spawns a fullscreen task that starts only if `WM_DESTROY` has yet to run.
pub(crate) fn spawn_unless_destroyed(
    window: &Rc<WindowsWindowInner>,
    task: impl Future<Output = ()> + 'static,
) -> Task<()> {
    let inner = window.clone();
    window.executor.spawn(async move {
        if !inner.state.fast_teardown.destroyed() {
            task.await;
        }
    })
}

