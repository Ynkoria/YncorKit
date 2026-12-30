use crate::camera::{CameraOrder, Watcher, place};
use super::texture::{refill, texture};
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
use yncorkit_video::Result;
use yncorkit_video::device::Device;
use yncorkit_video::painter::{Layer, RGB};
use yncorkit_video::types::Shape;

pub struct Inset {
    order: CameraOrder,
    watcher: Watcher,
    texture: Option<ID3D11Texture2D>,
    size: (u32, u32),
}

impl Inset {
    pub fn open(order: &CameraOrder) -> Result<Self> {
        let watcher = Watcher::start(order.device.clone())?;
        Ok(Self { order: order.clone(), watcher, texture: None, size: (0, 0) })
    }

    pub fn update(&mut self, device: &Device) -> Result<()> {
        if self.watcher.is_over() {
            self.texture = None;
            return Ok(());
        }
        let Some(picture) = self.watcher.take() else {
            return Ok(());
        };
        let size = (picture.width, picture.height);
        match &self.texture {
            Some(known) if self.size == size => refill(device, known, size.0, &picture.pixels),
            _ => self.texture = Some(texture(device, size, &picture.pixels)?),
        }
        self.size = size;
        Ok(())
    }

    pub fn layer(&self, shape: Shape) -> Option<Layer<'_>> {
        let from = RECT { left: 0, top: 0, right: self.size.0 as i32, bottom: self.size.1 as i32 };
        self.texture.as_ref().map(|texture| Layer {
            texture,
            slice: 0,
            colors: RGB,
            from,
            to: place(&self.order, self.size, shape),
            turn: 0,
            is_clear: false,
            strength: 1.,
        })
    }
}
