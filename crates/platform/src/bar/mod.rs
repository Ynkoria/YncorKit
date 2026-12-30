mod acts;
mod apps;
mod calm;
mod covered;
mod filling;
mod front;
mod glow;
mod icons;
mod keeper;
mod messages;
mod pane;
mod place;
mod quiet;
mod regions;
mod reserve;
mod screens;
mod store_apps;
mod sweep;
mod tones;
mod touching;
mod tray;
mod walls;
mod win_keys;
mod windows_bar;
mod windows_look;
mod windows_pins;

pub use acts::{
    Panel, Running, has_contrast_theme, open_hidden_icons, open_panel, running, show_windows_bar,
};
pub use apps::{App, installed_apps, link_target};
pub use calm::never_takes_focus;
pub use covered::front_area;
pub use front::{bring, close, front_app, front_window, is_minimized, is_own, minimize};
pub use glow::{GLOW_CELLS, glow, glow_of};
pub use icons::{Picture, icon_of};
pub use keeper::{Front, Keeper, State};
pub use pane::{Order, is_maximized, lay, lift, see_through, show_in_recordings};
pub use place::{Area, Edge, allow_front, cut, height_room, let_through, put, show};
pub use quiet::is_quiet;
pub use regions::{Region, regions, tones_of};
pub use screens::{Screen, screens};
pub use store_apps::app_named;
pub use sweep::sweep;
pub use tones::tones;
pub use walls::Walls;
pub use win_keys::{WinKey, WinKeys};
pub use windows_bar::{hide_windows_bar, hide_windows_bar_again};
pub use windows_look::{WindowsLook, windows_look};
pub use windows_pins::{WindowsPin, windows_pins, windows_pins_changed};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wanted {
    pub edge: Edge,
    pub thickness: f32,
    pub reserves: bool,
    pub walls: Walls,
    pub screen: Option<String>,
    pub bar: isize,
    pub is_shown: bool,
    pub hides_windows: bool,
    pub above: Vec<String>,
}
