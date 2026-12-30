// Modified by Longbridge for gpui-fast.
// Modified by YNCOR for YncorKit.
//! Keeps the caption buttons clickable at the top edge of a window with a hidden title bar.
//!
//! Upstream's `handle_hit_test_msg` answers `HTTOP`/`HTTOPRIGHT` for the whole top frame band
//! before looking at what the app reported under the pointer, so the top few pixels of the
//! close, maximize and minimize buttons resize the window instead of pressing the button
//! (longbridge/gpui-kit#4598). A caption button wins over the resize band; the rest of the top
//! edge still resizes.

use windows::Win32::UI::WindowsAndMessaging::{HTCLOSE, HTMAXBUTTON, HTMINBUTTON};

/// The hit-test result to return before the top resize band check, if `area` is a caption button.
pub(crate) fn before_resize_band(area: Option<isize>) -> Option<isize> {
    area.filter(|&area| {
        area == HTCLOSE as isize || area == HTMAXBUTTON as isize || area == HTMINBUTTON as isize
    })
}

