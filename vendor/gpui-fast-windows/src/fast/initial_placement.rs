// Modified by Longbridge for gpui-fast.
// Modified by YNCOR for YncorKit.
//! Create a window on the display it opens on, at the size it opens with.
//!
//! Upstream creates every window with `CW_USEDEFAULT`, which puts it on the
//! primary display, then moves it into place with `SetWindowPlacement`, its
//! physical rect computed with the target display's scale factor. When the
//! target display's scale factor differs from the primary's, the move crosses
//! a DPI boundary: Windows sends `WM_DPICHANGED` with a suggested rect scaled
//! once more by the ratio of the two DPIs, and the window applies it. A window
//! asked for 800×600 on a 150% display beside a 100% primary opens at
//! 1200×900, and a window restoring bounds it saved grows by that ratio every
//! time it opens.
//!
//! Creating the window at its final physical rect places it on the target
//! display from the start, so it gets that display's DPI when it is created
//! and the placement that follows never crosses a DPI boundary. The rect is
//! the client area; `SetWindowPlacement` still adds the frame afterwards, on
//! the same display.
//!
//! Upstream now creates windows at their final rect itself (#350), so only
//! the regression tests below remain.

