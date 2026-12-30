use crate::Result;
use crate::media::{MediaSession, attributes};
use crate::reader::{Picture, Reader};
use crate::types::halves;
use windows::Win32::Media::MediaFoundation::{
    IMFActivate, IMFMediaSource, IMFMediaType, MF_DEVSOURCE_ATTRIBUTE_FRIENDLY_NAME,
    MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE, MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID,
    MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK, MF_MT_FRAME_RATE, MF_MT_FRAME_SIZE,
    MFEnumDeviceSources,
};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::core::{Error, GUID, PWSTR};

const TALLEST: u32 = 720;
const SMOOTH: u32 = 24;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CameraDevice {
    pub id: String,
    pub name: String,
}

pub struct Camera {
    source: IMFMediaSource,
    reader: Reader,
    size: (u32, u32),
}

impl Camera {
    pub fn open(id: Option<&str>) -> Result<Self> {
        let mut found = sources()?.into_iter();
        let activate = match id {
            Some(id) => found.find(|source| device_of(source).is_ok_and(|known| known.id == id)),
            None => found.next(),
        };
        let source: IMFMediaSource =
            unsafe { activate.ok_or_else(Error::empty)?.ActivateObject() }?;
        let reader = Reader::of_source(&source)?;
        let size = best_size(&reader.video_kinds()).ok_or_else(Error::empty)?;
        reader.read_pictures(size)?;
        Ok(Self { source, reader, size })
    }

    pub fn next(&self) -> Result<Option<Picture>> {
        self.reader.next_picture(self.size)
    }
}

impl Drop for Camera {
    fn drop(&mut self) {
        let _ = unsafe { self.source.Shutdown() };
    }
}

pub fn cameras() -> Result<Vec<CameraDevice>> {
    let _session = MediaSession::open()?;
    sources()?.iter().map(device_of).collect()
}

fn sources() -> Result<Vec<IMFActivate>> {
    let wanted = attributes()?;
    let mut found: *mut Option<IMFActivate> = std::ptr::null_mut();
    let mut count = 0;
    unsafe {
        wanted.SetGUID(
            &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE,
            &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID,
        )?;
        MFEnumDeviceSources(&wanted, &mut found, &mut count)?;
        let sources = (0..count as usize).filter_map(|index| (*found.add(index)).take()).collect();
        CoTaskMemFree(Some(found.cast()));
        Ok(sources)
    }
}

fn device_of(source: &IMFActivate) -> Result<CameraDevice> {
    Ok(CameraDevice {
        id: text(source, &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK)?,
        name: text(source, &MF_DEVSOURCE_ATTRIBUTE_FRIENDLY_NAME)?,
    })
}

fn text(source: &IMFActivate, key: &GUID) -> Result<String> {
    let (mut value, mut length) = (PWSTR::null(), 0);
    unsafe {
        source.GetAllocatedString(key, &mut value, &mut length)?;
        let text = String::from_utf16_lossy(value.as_wide());
        CoTaskMemFree(Some(value.0.cast()));
        Ok(text)
    }
}

fn best_size(kinds: &[IMFMediaType]) -> Option<(u32, u32)> {
    let sizes = kinds.iter().filter_map(|kind| unsafe {
        let (frames, seconds) = halves(kind.GetUINT64(&MF_MT_FRAME_RATE).ok()?);
        Some((halves(kind.GetUINT64(&MF_MT_FRAME_SIZE).ok()?), frames / seconds.max(1)))
    });
    best_of(&sizes.collect::<Vec<_>>())
}

fn best_of(sizes: &[((u32, u32), u32)]) -> Option<(u32, u32)> {
    let rank = |((width, height), rate): &((u32, u32), u32)| {
        let is_small = *height <= TALLEST;
        let area = i64::from(*width) * i64::from(*height);
        (*rate >= SMOOTH, is_small, if is_small { area } else { -area })
    };
    sizes.iter().max_by_key(|size| rank(size)).map(|(size, _)| *size)
}

#[cfg(test)]
mod tests {
    use super::best_of;

    #[test]
    fn a_smooth_and_small_picture_is_preferred() {
        let sizes = [((1920, 1080), 30), ((1280, 720), 30), ((640, 480), 30), ((1280, 960), 10)];
        assert_eq!(best_of(&sizes), Some((1280, 720)));
        assert_eq!(best_of(&[((1280, 720), 10), ((640, 480), 30)]), Some((640, 480)));
        assert_eq!(best_of(&[((3840, 2160), 30), ((1920, 1080), 30)]), Some((1920, 1080)));
        assert_eq!(best_of(&[]), None);
    }
}
