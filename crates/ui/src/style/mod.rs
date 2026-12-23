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
mod colors;
mod elements;
mod glow;
mod logo;
mod segment;
mod slider;
mod surfaces;
mod theme;

pub use button::*;
pub use colors::*;
pub use elements::*;
pub use glow::*;
pub use logo::logo;
pub use segment::*;
pub use slider::*;
pub use surfaces::*;
pub use theme::*;
