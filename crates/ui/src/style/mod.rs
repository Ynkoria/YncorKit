macro_rules! icon {
    ($name:literal) => {
        gpui::svg().data(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/icons/",
            $name,
            ".svg"
        )))
    };
}
pub(crate) use icon;

mod button;
mod chart;
mod chip;
mod colors;
mod elements;
mod glow;
mod held;
mod hint;
mod logo;
mod menu_list;
mod motion;
mod page;
mod ring;
mod segment;
mod slider;
mod surfaces;
mod theme;

pub use button::*;
pub use chart::*;
pub use chip::*;
pub use colors::*;
pub use elements::*;
pub use glow::*;
pub use held::*;
pub use hint::hint;
pub use logo::logo;
pub use menu_list::*;
pub use motion::*;
pub use page::*;
pub use segment::*;
pub use slider::*;
pub use surfaces::*;
pub use theme::*;
