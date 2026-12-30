// Modified by Longbridge for gpui-fast.
// Modified by YNCOR for YncorKit.
use gpui::{ScrollDelta, point};
use windows::Win32::UI::WindowsAndMessaging::WHEEL_DELTA;

// Sentinel returned by SPI_GETWHEELSCROLLLINES for one screen at a time.
const WHEEL_PAGESCROLL: u32 = u32::MAX;

pub(crate) fn scroll_delta(delta: i16, scroll_amount: u32, horizontal: bool) -> ScrollDelta {
    let detents = f32::from(delta) / WHEEL_DELTA as f32;
    if horizontal {
        ScrollDelta::Lines(point(detents * scroll_amount as f32, 0.))
    } else if scroll_amount == WHEEL_PAGESCROLL {
        ScrollDelta::Pages(point(0., detents))
    } else {
        ScrollDelta::Lines(point(0., detents * scroll_amount as f32))
    }
}

