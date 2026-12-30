mod hook;
mod keys;
mod listener;
mod tray;

pub(crate) use hook::protected_game_is_active;
pub use keys::{Shortcut, Trigger, is_shift_down};
pub use listener::{Listener, show_running};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Watched {
    pub shortcuts: Vec<Shortcut>,
    pub mod_keys: Vec<Shortcut>,
    pub video_keys: Vec<Shortcut>,
    pub tray: Option<TrayTexts>,
    pub recording: bool,
    pub clipboard: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TrayTexts {
    pub name: String,
    pub open: String,
    pub quit: String,
    pub close_bar: Option<String>,
    pub safe_mode: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScreenPoint {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Signal {
    Pressed(ScreenPoint),
    Released(ScreenPoint),
    KeyPressed(ScreenPoint),
    OtherKeyPressed(Shortcut),
    ClickedElsewhere(ScreenPoint),
    Recorded(Shortcut),
    ShortcutTaken(Shortcut),
    Copied,
    Show,
    Quit,
    CloseBar,
    ReopenSafely,
}
