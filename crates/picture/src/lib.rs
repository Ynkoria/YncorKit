mod codec;
mod image;
mod resize;

pub use codec::{Rows, decode, encode};
pub use image::{Delay, Frame, RgbaImage};
