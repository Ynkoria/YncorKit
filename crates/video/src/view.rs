use crate::Result;
use crate::canvas::{Canvas, Shrinker};
use crate::device::Device;
use crate::look::shrunk;
use crate::reader::{Details, Picture, Reader, Shot, picture_of};
use crate::writer::texture_of;
use std::path::Path;

pub struct View {
    pub reader: Reader,
    pub details: Details,
    size: (u32, u32),
    fast: Option<(Shrinker, Canvas)>,
}

impl View {
    pub fn open(path: &Path, room: (u32, u32)) -> Result<Self> {
        let device = Device::first()?;
        let reader = Reader::open(path, Some(&device))?;
        let details = reader.details()?;
        let size = shrunk((details.width, details.height), room);
        let fast = fast_way(&reader, &device, room).ok();
        if fast.is_none() {
            reader.read_pictures(size)?;
        }
        reader.go_to(0)?;
        Ok(Self { reader, details, size, fast })
    }

    pub fn picture(&mut self, shot: &Shot) -> Result<Picture> {
        let Some((shrinker, canvas)) = &mut self.fast else {
            return picture_of(&shot.sample, self.size);
        };
        let sheet = canvas.drawn(self.size)?;
        shrinker.paint(shot, &sheet)?;
        canvas.copy(&sheet, self.size)
    }
}

fn fast_way(reader: &Reader, device: &Device, room: (u32, u32)) -> Result<(Shrinker, Canvas)> {
    reader.read_frames()?;
    if let Some(shot) = reader.next_shot()? {
        texture_of(&shot.sample)?;
    }
    Ok((Shrinker::new(reader, device, room)?, Canvas::new(device.clone())))
}
