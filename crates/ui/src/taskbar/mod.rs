mod bar;
mod decor;
mod desk;
mod link;
mod palettes;
mod preview;
mod runner;
mod scene;
pub mod settings;
mod skin;
mod surface;
mod tints;
pub mod visuals;
mod wallpaper;
mod wishes;
mod zones;

pub use bar::{drawable, run};
pub use decor::{DecorPreview, DecorStills, Half};
pub use link::{ARGUMENT, Look, Work};
pub use preview::{BarPreview, Labels, Stills};
pub use runner::{apply, is_running, tell};
pub use wishes::moved;

pub const IS_OFFERED: bool = cfg!(feature = "taskbar");
