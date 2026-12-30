// Modified by Longbridge for gpui-fast.
// Modified by YNCOR for YncorKit.
//! The room a popup gets: the work area of the monitor containing the point
//! it is attached at, else of the window's monitor.

use gpui_util::ResultExt as _;
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, POINT, RECT},
        Graphics::Gdi::{
            EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITOR_DEFAULTTONEAREST,
            MONITORINFO, MonitorFromWindow,
        },
    },
    core::BOOL,
};

/// A monitor, in screen pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Monitor {
    /// All of it (`rcMonitor`).
    pub(super) area: RECT,
    /// What windows may use (`rcWork`).
    pub(super) work: RECT,
}

/// The work area of the monitor containing `at`, else of
/// `monitors[window_monitor]`, the window's.
pub(super) fn room_at(
    monitors: &[Monitor],
    window_monitor: Option<usize>,
    at: POINT,
) -> Option<RECT> {
    monitors
        .iter()
        .find(|monitor| contains(&monitor.area, at))
        .or_else(|| monitors.get(window_monitor?))
        .map(|monitor| monitor.work)
}

fn contains(rect: &RECT, point: POINT) -> bool {
    point.x >= rect.left && point.x < rect.right && point.y >= rect.top && point.y < rect.bottom
}

/// Every monitor, and which of them is `window`'s (`MonitorFromWindow`).
pub(super) fn monitors(window: HWND) -> (Vec<Monitor>, Option<usize>) {
    let mut handles: Vec<HMONITOR> = Vec::new();
    unsafe {
        EnumDisplayMonitors(
            None,
            None,
            Some(push_monitor),
            LPARAM(&mut handles as *mut Vec<HMONITOR> as isize),
        )
        .ok()
        .log_err();
    }
    let window_monitor = unsafe { MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST) };
    let mut monitors = Vec::with_capacity(handles.len());
    let mut window_index = None;
    for handle in handles {
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !unsafe { GetMonitorInfoW(handle, &mut info) }.as_bool() {
            continue;
        }
        if handle == window_monitor {
            window_index = Some(monitors.len());
        }
        monitors.push(Monitor {
            area: info.rcMonitor,
            work: info.rcWork,
        });
    }
    (monitors, window_index)
}

unsafe extern "system" fn push_monitor(
    monitor: HMONITOR,
    _: HDC,
    _: *mut RECT,
    handles: LPARAM,
) -> BOOL {
    let handles = handles.0 as *mut Vec<HMONITOR>;
    unsafe { (*handles).push(monitor) };
    BOOL(1)
}

