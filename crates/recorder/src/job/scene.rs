use yncorkit_video::device::Device;
use yncorkit_video::painter::{Layer, Painter, RGB};
use crate::screen::View;
use yncorkit_video::types::Shape;
use yncorkit_video::writer::Frame;
use yncorkit_video::Result;
use crate::recorder::Order;
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
use windows::core::Error;
use super::clicks::Clicks;
use super::inset::Inset;
use super::texture::texture;

pub struct Scene {
    view: View,
    painter: Painter,
    device: Device,
    shape: Shape,
    shows_pointer: bool,
    pointer: Option<ID3D11Texture2D>,
    clicks: Option<Clicks>,
    inset: Option<Inset>,
}

impl Scene {
    pub fn new(
        view: View,
        painter: Painter,
        device: Device,
        order: &Order,
        shape: Shape,
    ) -> Self {
        let shows_pointer = order.pointer;
        let clicks = order.clicks.then(|| Clicks::new(&device).ok()).flatten();
        let inset = order.camera.as_ref().and_then(|camera| Inset::open(camera).ok());
        Self { view, painter, device, shape, shows_pointer, pointer: None, clicks, inset }
    }

    pub fn is_closed(&self) -> bool {
        self.view.is_closed()
    }

    pub fn update(&mut self) -> Result<()> {
        self.view.update(0)?;
        let pointer = self.view.pointer().filter(|pointer| pointer.is_new && self.shows_pointer);
        if let Some(pointer) = pointer {
            let size = (pointer.width, pointer.height);
            self.pointer = Some(texture(&self.device, size, &pointer.pixels)?);
            pointer.is_new = false;
        }
        if let Some(clicks) = &mut self.clicks {
            clicks.update();
        }
        if let Some(inset) = &mut self.inset {
            inset.update(&self.device)?;
        }
        Ok(())
    }

    pub fn paint(&self, frame: &Frame) -> Result<()> {
        let picture = self.view.picture().ok_or_else(Error::empty)?;
        let seen = self.view.seen(self.shape)?;
        let mut layers = vec![Layer {
            texture: picture,
            slice: 0,
            colors: RGB,
            from: seen.from,
            to: seen.to,
            turn: seen.turn,
            is_clear: false,
            strength: 1.,
        }];
        layers.extend(self.inset.as_ref().and_then(|inset| inset.layer(self.shape)));
        let clicks = self.clicks.as_ref();
        layers.extend(clicks.and_then(|clicks| clicks.layer(seen.desktop, self.shape)));
        let pointer = self.pointer.as_ref().filter(|_| self.shows_pointer);
        if let Some((texture, (from, to))) = pointer.zip(self.view.pointer_place()) {
            layers.push(Layer {
                texture,
                slice: 0,
                colors: RGB,
                from,
                to: self.scaled(to, seen.desktop),
                turn: 0,
                is_clear: true,
                strength: 1.,
            });
        }
        self.painter.paint((&frame.texture, frame.slice), &layers)
    }

    fn scaled(&self, part: RECT, area: RECT) -> RECT {
        let across = f64::from(self.shape.width) / f64::from(area.right - area.left);
        let down = f64::from(self.shape.height) / f64::from(area.bottom - area.top);
        let place = |value: i32, scale: f64| (f64::from(value) * scale).round() as i32;
        let (left, top) = (place(part.left, across), place(part.top, down));
        RECT {
            left,
            top,
            right: place(part.right, across).max(left + 1),
            bottom: place(part.bottom, down).max(top + 1),
        }
    }
}
