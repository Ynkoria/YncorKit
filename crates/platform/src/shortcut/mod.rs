mod hook;
mod keys;
mod listener;
mod tray;

pub use keys::{Shortcut, Trigger};
pub use listener::{Listener, show_running};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Watched {
    pub shortcuts: Vec<Shortcut>,
    pub tray: Option<TrayTexts>,
    pub recording: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TrayTexts {
    pub name: String,
    pub open: String,
    pub quit: String,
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
    ClickedElsewhere(ScreenPoint),
    Recorded(Shortcut),
    ShortcutTaken(Shortcut),
    Show,
    Quit,
}
