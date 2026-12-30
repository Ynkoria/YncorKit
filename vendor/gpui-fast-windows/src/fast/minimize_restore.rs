// Modified by Longbridge for gpui-fast.
// Modified by YNCOR for YncorKit.
//! Keeps the renderer sized to the window across minimize and restore.
//!
//! Upstream's `handle_size_msg` skips `DirectXRenderer::resize` on the first
//! non-minimized `WM_SIZE` after `SIZE_MINIMIZED`, expecting a macOS-style
//! `update_drawable_size_even_if_unchanged` path that Windows does not have.
//! Restoring a window at a different size than it had before minimizing (for
//! example, maximizing or snapping from minimized, or restoring after a
//! display/DPI change) updates `logical_size` and GPUI's `viewport_size` while
//! leaving the DXGI swap chain and `D3D11_VIEWPORT` at the pre-minimize size,
//! clipping the newly exposed region until another resize arrives.
//!
//! It also:
//! - overwrote `restore_from_minimized` unconditionally on every
//!   `SIZE_MINIMIZED`, so a duplicate `SIZE_MINIMIZED` replaced the saved
//!   `request_frame` callback with `None`;
//! - treated `SIZE_MAXHIDE` / `SIZE_MAXSHOW` (which Windows sends to `WS_POPUP`
//!   windows with `lparam == 0`) as normal resizes, shrinking the swap chain to
//!   1x1 and prematurely leaving the minimized state.

use windows::Win32::{
    Foundation::WPARAM,
    UI::WindowsAndMessaging::{IsIconic, SIZE_MAXIMIZED, SIZE_RESTORED},
};

use crate::WindowsWindowInner;

/// Forwarded to by `WindowsWindowInner::handle_size_msg` on `SIZE_MINIMIZED`.
/// Saves `request_frame` only when one is present, so a second `SIZE_MINIMIZED`
/// before restore cannot overwrite it with `None`.
pub(crate) fn on_minimized(window: &WindowsWindowInner) {
    // WM_SIZE can re-enter a draw. In that case the idle timer still runs.
    if let Ok(mut renderer) = window.state.renderer.try_borrow_mut() {
        gpui_renderer_d3d11::fast::release_tiles(&mut renderer);
    }
    if let Some(request_frame) = window.state.callbacks.request_frame.take() {
        window.state.restore_from_minimized.set(Some(request_frame));
    }
}

/// Forwarded to by `WindowsWindowInner::handle_size_msg` on non-minimized
/// `WM_SIZE`.
///
/// Returns `None` for notifications that do not resize this window
/// (`SIZE_MAXHIDE` / `SIZE_MAXSHOW`, which carry `lparam == 0`) or while the
/// HWND is still iconic. For `SIZE_RESTORED` and `SIZE_MAXIMIZED`, restores a
/// saved `request_frame` without clobbering a newer callback registered while
/// minimized, and returns `Some(true)` so `handle_size_change` resizes the
/// renderer (`D3D11Renderer::try_resize` already short-circuits when the
/// physical size is unchanged).
pub(crate) fn on_restored(window: &WindowsWindowInner, wparam: WPARAM) -> Option<bool> {
    match wparam.0 as u32 {
        SIZE_RESTORED | SIZE_MAXIMIZED => {}
        _ => return None,
    }
    if unsafe { IsIconic(window.hwnd) }.as_bool() {
        return None;
    }
    if let Some(saved) = window.state.restore_from_minimized.take() {
        let current = window.state.callbacks.request_frame.take();
        window
            .state
            .callbacks
            .request_frame
            .set(current.or(Some(saved)));
    }
    window.state.fast_frame_request.resume_deferred();
    Some(true)
}

