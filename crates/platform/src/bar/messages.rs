use windows::Win32::UI::WindowsAndMessaging::{WM_APP, WM_USER};

pub const APPLY: u32 = WM_APP + 1;
pub const END: u32 = WM_APP + 2;
pub const RESERVED: u32 = WM_USER + 40;
pub const LOOK: u32 = WM_APP + 3;
pub const LOOK_TIMER: usize = 1;
pub const SETTLE_TIMER: usize = 2;
