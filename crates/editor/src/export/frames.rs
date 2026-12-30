use yncorkit_video::device::Device;
use yncorkit_video::painter::{Layer, VIDEO};
use yncorkit_video::reader::{Details, Reader, Shot, ticks};
use yncorkit_video::types::Shape;
use yncorkit_video::writer::texture_of;
use yncorkit_video::Result;
use crate::{Crop, Piece};
use super::ahead::Ahead;
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
use windows::core::Error;

pub struct Frames {
    shots: Ahead,
    details: Details,
    current: Option<Shot>,
    next: Option<Shot>,
}

impl Frames {
    pub fn open(piece: &Piece, device: &Device) -> Result<Self> {
        let reader = Reader::open(&piece.path, Some(device))?;
        let details = reader.details()?;
        reader.read_frames()?;
        let shots = Ahead::start(reader, ticks(piece.starts_at()))?;
        let next = shots.next()?;
        Ok(Self { shots, details, current: None, next })
    }

    pub fn at(&mut self, time: i64) -> Result<(ID3D11Texture2D, u32)> {
        while self.next.as_ref().is_some_and(|next| self.current.is_none() || next.time <= time) {
            self.current = self.next.take();
            self.next = self.shots.next()?;
        }
        texture_of(&self.current.as_ref().ok_or_else(Error::empty)?.sample)
    }

    pub fn layer<'a>(
        &self,
        texture: &'a ID3D11Texture2D,
        slice: u32,
        crop: Option<Crop>,
        shape: Shape,
    ) -> Layer<'a> {
        let from = cropped((self.details.width, self.details.height), crop);
        let to = centered(from, shape);
        Layer { texture, slice, colors: VIDEO, from, to, turn: 0, is_clear: false, strength: 1. }
    }
}

pub fn cropped((width, height): (u32, u32), crop: Option<Crop>) -> RECT {
    let crop = crop.unwrap_or(Crop { left: 0., top: 0., right: 1., bottom: 1. });
    let place = |part: f32, side: u32| (part.clamp(0., 1.) * side as f32 / 2.).round() as i32 * 2;
    let (left, top) = (place(crop.left, width), place(crop.top, height));
    RECT {
        left,
        top,
        right: place(crop.right, width).max(left + 2).min(width as i32),
        bottom: place(crop.bottom, height).max(top + 2).min(height as i32),
    }
}

fn centered(from: RECT, shape: Shape) -> RECT {
    let (width, height) = (f64::from(from.right - from.left), f64::from(from.bottom - from.top));
    let (room, tall) = (f64::from(shape.width), f64::from(shape.height));
    let scale = (room / width).min(tall / height);
    let near = |side: f64, room: f64| if (room - side).abs() <= 2. { room } else { side };
    let (width, height) = (near(width * scale, room), near(height * scale, tall));
    let (left, top) = ((room - width) / 2., (tall - height) / 2.);
    RECT {
        left: left.round() as i32,
        top: top.round() as i32,
        right: (left + width).round() as i32,
        bottom: (top + height).round() as i32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values(area: RECT) -> [i32; 4] {
        [area.left, area.top, area.right, area.bottom]
    }

    #[test]
    fn a_crop_becomes_whole_pixels() {
        let crop = Crop { left: 0.25, top: 0., right: 0.75, bottom: 0.5 };
        assert_eq!(values(cropped((1920, 1080), Some(crop))), [480, 0, 1440, 540]);
        assert_eq!(values(cropped((1920, 1080), None)), [0, 0, 1920, 1080]);
    }

    #[test]
    fn a_different_form_is_centered() {
        let shape = Shape { width: 1920, height: 1080, rate: 60 };
        let tall = RECT { left: 0, top: 0, right: 540, bottom: 1080 };
        assert_eq!(values(centered(tall, shape)), [690, 0, 1230, 1080]);
        let same = RECT { left: 0, top: 0, right: 640, bottom: 360 };
        assert_eq!(values(centered(same, shape)), [0, 0, 1920, 1080]);
    }
}
