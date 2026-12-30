// Modified by Longbridge for gpui-fast.
// Modified by YNCOR for YncorKit.
//! Popups shown beyond a window (`gpui::Deferred::beyond_window`) on
//! Windows.
//!
//! Each popup is two borderless windows ([`panel`]), never activated, so the
//! GPUI window keeps the keyboard:
//!
//! - one that shows it, drawn through DirectComposition with the GPUI
//!   window's renderer, sharing its device and atlas ([`surface`]). It is
//!   never hit (`WS_EX_TRANSPARENT` on a layered window): the pointer always
//!   goes through it;
//! - one that takes its input, exactly over it, drawing nothing, whose
//!   window region is the union of what can be hit in the popup. The system
//!   hit-tests that region: over what can be hit, the press is the popup's;
//!   anywhere else (a shadow, the room kept around what it draws) it goes to
//!   whatever is below, of any process. Pass-through is the windows' shape,
//!   as with XShape on X11, and nothing follows the pointer.
//!
//! Both are placed in screen pixels at the popup's frame in the window's
//! client area, follow the window as it moves, and are shown, hidden and
//! kept for the next popups together.
//!
//! Owners keep them stacked: the showing window is owned by the GPUI window,
//! or, for a popup opened from another, by that one's input window; the
//! input window is owned by its showing window. An owned window stays above
//! its owner, so each popup takes the pointer above what it shows, and a
//! popup opened from another (a submenu) shows and takes the pointer above
//! that one where they overlap.
//!
//! The room a popup gets is the work area (`rcWork`) of the monitor
//! containing the point it is attached at, else of the window's monitor
//! (`MonitorFromWindow`). A window drawn without DirectComposition has none,
//! and its popups stay in it.
//!
//! A press GPUI cannot see — on another application, or anything else that
//! takes the activation from the window — reaches the popups as
//! `PopupFrame::outside_press`; a press on the window's frame GPUI sees
//! itself, as a press outside its client area.
//!
//! For UI Automation, what a popup draws is in the GPUI window's tree; the
//! popup's windows are left out of the control and content views ([`uia`]).

mod panel;
mod room;
mod uia;

use std::{cell::RefCell, rc::Rc};

use yncorkit_base::error::{Context as _, Result};
use gpui::{Bounds, Pixels, PlatformPopupHost, Point, PopupFrame, Scene, point, px, size};
use gpui_util::ResultExt;
use gpui_util::collections::FxHashMap;
use windows::Win32::{
    Foundation::{HWND, POINT, RECT},
    Graphics::Gdi::ClientToScreen,
    UI::{
        Input::KeyboardAndMouse::{GetCapture, ReleaseCapture},
        WindowsAndMessaging::{
            DestroyWindow, GetCursorPos, HWND_TOP, IsIconic, IsWindowVisible, SET_WINDOW_POS_FLAGS,
            SW_HIDE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSIZE, SWP_NOZORDER,
            SWP_SHOWWINDOW, SetWindowPos, ShowWindow, WindowFromPoint,
        },
    },
};

use crate::{WindowsWindow, WindowsWindowInner, window_from_hwnd};

use gpui_renderer_d3d11::fast::popup_surface::{self as surface, Surface};

use super::teardown::Teardown;

/// The most hidden popups a GPUI window keeps for its next popups.
const POOL_SIZE: usize = 4;

thread_local! {
    /// The popups of each GPUI window, by its window handle.
    static HOSTS: RefCell<FxHashMap<isize, Host>> = RefCell::default();
}

#[derive(Default)]
struct Host {
    /// The GPUI window's state, to find the host from its window procedure.
    inner: usize,
    shown: FxHashMap<u64, Panel>,
    pool: Vec<Panel>,
    /// The input window the pointer is over, which tracks its leaving.
    pointer_in: Option<isize>,
}

struct Panel {
    /// The window that shows the popup, never hit.
    visual: HWND,
    /// The window over it that takes the popup's input, shaped to what can
    /// be hit.
    input: HWND,
    surface: Option<Surface>,
    /// The window `visual` is owned by: the GPUI window, or the input window
    /// of the popup it was opened from.
    owner: HWND,
    /// Where it is in the GPUI window's client area, in device pixels.
    rect: RECT,
    /// The rectangles `input` is shaped to, in its own device pixels, as
    /// last set; `None` until they are set again.
    shape: Option<Vec<RECT>>,
    visible: bool,
}

impl Drop for Panel {
    fn drop(&mut self) {
        self.surface = None;
        // The input window goes with its owner, the showing window; first,
        // as nothing may be left owned by a window being destroyed.
        let _ = unsafe { DestroyWindow(self.input) };
        let _ = unsafe { DestroyWindow(self.visual) };
    }
}

/// Forwarded to by `WindowsWindow::popup_host`.
pub(crate) fn host(window: &WindowsWindow) -> Option<&dyn PlatformPopupHost> {
    Some(window)
}

fn hwnd_of(window: &WindowsWindow) -> Option<HWND> {
    Some(HWND(gpui::PlatformWindow::native_handle(window) as *mut _))
}

/// The GPUI window whose state is `inner`, if it shows popups or did.
fn hwnd_of_inner(inner: &WindowsWindowInner) -> Option<HWND> {
    let inner = inner as *const WindowsWindowInner as usize;
    HOSTS.with_borrow(|hosts| {
        hosts
            .iter()
            .find(|(_, host)| host.inner == inner)
            .map(|(hwnd, _)| HWND(*hwnd as *mut _))
    })
}

/// The screen position of `hwnd`'s client area.
fn client_origin(hwnd: HWND) -> POINT {
    let mut origin = POINT::default();
    unsafe { ClientToScreen(hwnd, &mut origin) }.ok().log_err();
    origin
}

impl PlatformPopupHost for WindowsWindow {
    fn popup_room(&self, at: Point<Pixels>) -> Option<Bounds<Pixels>> {
        // After `WM_DESTROY`, which removed the window's popups, nothing may
        // add them back for a handle that is gone.
        if self.inner.state.fast_teardown.destroyed() {
            return None;
        }
        let hwnd = hwnd_of(self)?;
        let composes = self
            .inner
            .state
            .renderer
            .try_borrow()
            .is_ok_and(|renderer| gpui_renderer_d3d11::fast::composes(&renderer));
        if !composes {
            return None;
        }
        HOSTS.with_borrow_mut(|hosts| {
            hosts.entry(hwnd.0 as isize).or_default().inner = Rc::as_ptr(&self.inner) as usize;
        });
        room(hwnd, self.inner.state.scale_factor.get(), at)
    }

    fn present_popup(&self, popup: &PopupFrame, scene: &Scene) {
        if self.inner.state.fast_teardown.destroyed() {
            return;
        }
        if let Some(window) = hwnd_of(self) {
            present(self, window, popup, scene).log_err();
        }
    }

    fn hide_popup(&self, popup: u64) {
        let Some(window) = hwnd_of(self) else {
            return;
        };
        let key = window.0 as isize;
        let Some(mut panel) =
            HOSTS.with_borrow_mut(|hosts| hosts.get_mut(&key)?.shown.remove(&popup))
        else {
            return;
        };
        let teardown = &self.inner.state.fast_teardown;
        hide(&mut panel, teardown);
        if teardown.destroyed() {
            return;
        }

        // Keep the hidden panel and any popups opened from it owned by the
        // GPUI window, so they can outlive their current popup owner.
        if panel.owner != window {
            panel::set_owner(panel.visual, window);
            if teardown.destroyed() {
                return;
            }
            panel.owner = window;
        }
        let hidden = panel.input;
        let opened: Vec<_> = HOSTS.with_borrow(|hosts| {
            hosts
                .get(&key)
                .into_iter()
                .flat_map(|host| &host.shown)
                .filter_map(|(&id, panel)| (panel.owner == hidden).then_some(id))
                .collect()
        });
        for id in opened {
            let visual = HOSTS.with_borrow_mut(|hosts| {
                let panel = hosts.get_mut(&key)?.shown.get_mut(&id)?;
                if panel.owner != hidden {
                    return None;
                }
                panel.owner = window;
                Some(panel.visual)
            });
            if let Some(visual) = visual {
                panel::set_owner(visual, window);
                if teardown.destroyed() {
                    return;
                }
            }
        }
        let closed = HOSTS.with_borrow_mut(|hosts| {
            if let Some(host) = hosts
                .get_mut(&key)
                .filter(|host| host.pool.len() < POOL_SIZE)
            {
                host.pool.push(panel);
                None
            } else {
                Some(panel)
            }
        });
        drop(closed);
        if teardown.destroyed() {
            return;
        }
        // If the pointer was over it, it is over what was below it now; on a
        // later turn, as this runs while the window draws.
        self.inner
            .executor
            .spawn(async move {
                let mut at = POINT::default();
                let _ = unsafe { GetCursorPos(&mut at) };
                pointer_left(window, hidden, at)
            })
            .detach();
    }
}

/// The room of a popup attached at `at` (`window`'s client area's logical
/// pixels), in the same coordinates: the work area of the monitor
/// containing `at`, else of `window`'s monitor.
fn room(window: HWND, scale: f32, at: Point<Pixels>) -> Option<Bounds<Pixels>> {
    unsafe {
        if IsIconic(window).as_bool() || !IsWindowVisible(window).as_bool() {
            return None;
        }
    }
    let origin = client_origin(window);
    let (monitors, window_monitor) = room::monitors(window);
    let at = POINT {
        x: origin.x + (at.x.as_f32() * scale).round() as i32,
        y: origin.y + (at.y.as_f32() * scale).round() as i32,
    };
    let work = room::room_at(&monitors, window_monitor, at)?;
    Some(Bounds::new(
        point(
            px((work.left - origin.x) as f32 / scale),
            px((work.top - origin.y) as f32 / scale),
        ),
        size(
            px((work.right - work.left) as f32 / scale),
            px((work.bottom - work.top) as f32 / scale),
        ),
    ))
}

fn present(window: &WindowsWindow, hwnd: HWND, popup: &PopupFrame, scene: &Scene) -> Result<()> {
    let inner = &window.inner;
    let teardown = &inner.state.fast_teardown;
    let scale = inner.state.scale_factor.get();
    let (panel, owner) = HOSTS.with_borrow_mut(|hosts| {
        let host = hosts.entry(hwnd.0 as isize).or_default();
        host.inner = Rc::as_ptr(inner) as usize;
        let panel = host.shown.remove(&popup.id()).or_else(|| host.pool.pop());
        let owner = popup
            .parent()
            .and_then(|parent| host.shown.get(&parent))
            .map_or(hwnd, |parent| parent.input);
        (panel, owner)
    });
    let mut panel = match panel {
        Some(panel) => panel,
        None => {
            let windows = panel::create(hwnd, owner);
            if teardown.destroyed() && windows.is_none() {
                return Ok(());
            }
            let (visual, input) = windows.context("making a popup's windows")?;
            Panel {
                visual,
                input,
                surface: None,
                owner,
                rect: RECT::default(),
                shape: None,
                visible: false,
            }
        }
    };
    // Native window calls can dispatch messages that destroy the owner and
    // remove its host while this panel is out of the host's map.
    if teardown.destroyed() {
        return Ok(());
    }
    if panel.owner != owner {
        panel::set_owner(panel.visual, owner);
        if teardown.destroyed() {
            return Ok(());
        }
        panel.owner = owner;
    }
    let bounds = popup.bounds();
    let rect = RECT {
        left: (bounds.left().as_f32() * scale).round() as i32,
        top: (bounds.top().as_f32() * scale).round() as i32,
        right: (bounds.right().as_f32() * scale).round() as i32,
        bottom: (bounds.bottom().as_f32() * scale).round() as i32,
    };
    let width = (rect.right - rect.left).max(1) as u32;
    let height = (rect.bottom - rect.top).max(1) as u32;
    let drawn = inner
        .state
        .renderer
        .try_borrow_mut()
        .ok()
        .context("the renderer is drawing")
        .and_then(|mut renderer| {
            surface::draw(
                &mut renderer,
                &mut panel.surface,
                panel.visual,
                width,
                height,
                scene,
            )
        });
    if teardown.destroyed() {
        return Ok(());
    }
    let shape = shape(popup.input_regions(), &rect, scale);
    if panel.shape.as_ref() != Some(&shape) {
        yncorkit_base::log::debug!(
            "popup {:?}: takes the pointer in {shape:?}, at {rect:?} in the window",
            panel.input.0
        );
        panel::set_shape(panel.input, &shape);
        if teardown.destroyed() {
            return Ok(());
        }
        panel.shape = Some(shape);
    }
    if rect != panel.rect || !panel.visible {
        panel.rect = rect;
        place(hwnd, &panel, teardown);
        if teardown.destroyed() {
            return Ok(());
        }
    }
    // Shown once drawn: an empty popup would hide what is below it. On top,
    // so that it is above its owner even if it was kept from another popup
    // (a change of owner alone moves nothing), and the input window, already
    // shaped, above the one it is owned by.
    if !panel.visible && drawn.as_ref().is_ok_and(|drawn| *drawn) {
        for hwnd in [panel.visual, panel.input] {
            let result = unsafe {
                SetWindowPos(
                    hwnd,
                    Some(HWND_TOP),
                    0,
                    0,
                    0,
                    0,
                    SWP_SHOWWINDOW | SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
                )
            };
            if teardown.destroyed() {
                return Ok(());
            }
            result.log_err();
        }
        panel.visible = true;
    }
    HOSTS.with_borrow_mut(|hosts| {
        let Some(host) = hosts.get_mut(&(hwnd.0 as isize)) else {
            return Some(panel);
        };
        host.shown.insert(popup.id(), panel)
    });
    drawn.map(|_| ())
}

/// The rectangles a popup at `rect` (device pixels in the GPUI window's
/// client area) takes the pointer in: its input regions (logical pixels
/// there), in the popup's own device pixels, rounded outwards and cut to
/// the popup.
fn shape(regions: &[Bounds<Pixels>], rect: &RECT, scale: f32) -> Vec<RECT> {
    let width = rect.right - rect.left;
    let height = rect.bottom - rect.top;
    regions
        .iter()
        .filter_map(|region| {
            let cut = RECT {
                left: ((region.left().as_f32() * scale).floor() as i32 - rect.left).max(0),
                top: ((region.top().as_f32() * scale).floor() as i32 - rect.top).max(0),
                right: ((region.right().as_f32() * scale).ceil() as i32 - rect.left).min(width),
                bottom: ((region.bottom().as_f32() * scale).ceil() as i32 - rect.top).min(height),
            };
            (cut.left < cut.right && cut.top < cut.bottom).then_some(cut)
        })
        .collect()
}

/// Puts `panel`'s windows where it is in GPUI window `window`'s client area.
fn place(window: HWND, panel: &Panel, teardown: &Teardown) {
    let origin = client_origin(window);
    position(
        [panel.visual, panel.input],
        origin.x + panel.rect.left,
        origin.y + panel.rect.top,
        panel.rect.right - panel.rect.left,
        panel.rect.bottom - panel.rect.top,
        SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOOWNERZORDER,
        teardown,
    );
}

/// `SetWindowPos` for both of `panel`'s windows, which stay one over the
/// other.
fn position(
    windows: [HWND; 2],
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    flags: SET_WINDOW_POS_FLAGS,
    teardown: &Teardown,
) {
    for hwnd in windows {
        let result = unsafe { SetWindowPos(hwnd, None, x, y, width, height, flags) };
        if teardown.destroyed() {
            return;
        }
        result.log_err();
    }
}

fn hide(panel: &mut Panel, teardown: &Teardown) {
    if unsafe { GetCapture() } == panel.input {
        let result = unsafe { ReleaseCapture() };
        if teardown.destroyed() {
            return;
        }
        result.log_err();
    }
    if panel.visible {
        for hwnd in [panel.input, panel.visual] {
            let _ = unsafe { ShowWindow(hwnd, SW_HIDE) };
            if teardown.destroyed() {
                return;
            }
        }
        panel.visible = false;
    }
    // Shaped again for whatever it shows next.
    panel.shape = None;
}

/// Forwarded to by the GPUI window's `WM_MOVE`: its popups follow it.
pub(crate) fn moved(inner: &WindowsWindowInner) {
    let Some(window) = hwnd_of_inner(inner) else {
        return;
    };
    let origin = client_origin(window);
    let panels: Vec<_> = HOSTS.with_borrow(|hosts| {
        hosts
            .get(&(window.0 as isize))
            .into_iter()
            .flat_map(|host| host.shown.values())
            .map(|panel| ([panel.visual, panel.input], panel.rect))
            .collect()
    });
    let teardown = &inner.state.fast_teardown;
    for (windows, rect) in panels {
        position(
            windows,
            origin.x + rect.left,
            origin.y + rect.top,
            0,
            0,
            SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOOWNERZORDER | SWP_NOSIZE,
            teardown,
        );
        if teardown.destroyed() {
            return;
        }
    }
}

/// Forwarded to by the GPUI window's `WM_ACTIVATE`: once something else
/// takes the activation (another application, another window), its popups
/// hear of a press beyond them, on a later turn.
pub(crate) fn activated(inner: &Rc<WindowsWindowInner>, active: bool) {
    if active {
        return;
    }
    let Some(window) = hwnd_of_inner(inner) else {
        return;
    };
    let shown = HOSTS.with_borrow(|hosts| {
        hosts
            .get(&(window.0 as isize))
            .is_some_and(|host| !host.shown.is_empty())
    });
    if !shown {
        return;
    }
    let inner = inner.clone();
    inner
        .executor
        .clone()
        .spawn(async move {
            let _ = panel::dispatch(&inner, PopupFrame::outside_press());
        })
        .detach();
}

/// Forwarded to by the GPUI window's `WM_MOUSELEAVE`: `None` when the
/// pointer left it for one of its popups, which hand its input to it, so
/// that it stays hovered. Its own leave tracking ended all the same, and
/// starts again as the pointer comes back to it.
pub(crate) fn mouse_left(inner: &WindowsWindowInner) -> Option<()> {
    let Some(window) = hwnd_of_inner(inner) else {
        return Some(());
    };
    if popup_at(window, crate::fast::pointer_exit::message_point()).is_some() {
        inner.state.hovered.set(false);
        return None;
    }
    Some(())
}

/// Forwarded to by `fast::teardown` as the GPUI window is destroyed, after
/// its popups, which it owned.
pub(crate) fn destroyed(window: HWND) {
    let host = HOSTS.with_borrow_mut(|hosts| hosts.remove(&(window.0 as isize)));
    drop(host);
}

/// Forwarded to by `WindowsPlatform::run` once its message loop has ended and
/// the application's quit callbacks have run: frees the popups of the windows
/// still open. Their `WM_DESTROY` doesn't come before the process exits, so
/// they would otherwise be freed with this thread's locals, after `main`
/// returns; destroying a popup's windows then runs their window procedures,
/// which read thread locals already gone (`panel`'s `HELD`), and the panic
/// there, in an `extern "system"` function, aborts the process. Taken out
/// first, so that what destroying them sends may read `HOSTS`.
pub(crate) fn platform_stopped() {
    let hosts = HOSTS.with_borrow_mut(std::mem::take);
    drop(hosts);
}

/// The input window of a popup of `window` at screen point `at`, if one is:
/// only there, over what can be hit, is a popup found.
pub(crate) fn popup_at(window: HWND, at: POINT) -> Option<HWND> {
    let under = unsafe { WindowFromPoint(at) };
    HOSTS.with_borrow(|hosts| {
        hosts
            .get(&(window.0 as isize))?
            .shown
            .values()
            .find(|panel| panel.visible && panel.input == under)
            .map(|panel| panel.input)
    })
}

/// The pointer moved over input window `popup`: whether it came from
/// elsewhere, so the popup tracks its leaving.
fn pointer_entered(window: HWND, popup: HWND) -> bool {
    HOSTS.with_borrow_mut(|hosts| {
        let Some(host) = hosts.get_mut(&(window.0 as isize)) else {
            return false;
        };
        let entered = host.pointer_in != Some(popup.0 as isize);
        host.pointer_in = Some(popup.0 as isize);
        entered
    })
}

/// The pointer left input window `popup` (what can be hit in it) for screen
/// point `at`, or it hid: unless the pointer went to another of the window's
/// popups or to the window (its title bar and borders included), the window
/// is no longer hovered.
fn pointer_left(window: HWND, popup: HWND, at: POINT) {
    let was_in = HOSTS.with_borrow_mut(|hosts| {
        let host = hosts.get_mut(&(window.0 as isize))?;
        if host.pointer_in != Some(popup.0 as isize) {
            return None;
        }
        host.pointer_in.take()
    });
    if was_in.is_none()
        || popup_at(window, at).is_some()
        || unsafe { WindowFromPoint(at) } == window
    {
        return;
    }
    yncorkit_base::log::debug!("popup {:?}: the pointer left it, and the window", popup.0);
    if let Some(inner) = window_from_hwnd(window) {
        panel::set_hovered(&inner, false);
        panel::exited(&inner, window, at);
    }
}

