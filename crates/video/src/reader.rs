use crate::clock::SECOND;
use crate::device::Device;
use crate::media::attributes;
use crate::types::{halves, pair};
use crate::{Codec, Result};
use std::cell::Cell;
use std::path::Path;
use std::time::Duration;
use windows::Win32::Media::MediaFoundation::{
    IMFAttributes, IMFMediaSource, IMFMediaType, IMFSample, IMFSourceReader, MFCreateFile, MFCreateMediaType,
    MFCreateSourceReaderFromByteStream, MFCreateSourceReaderFromMediaSource, MFCreateSourceReaderFromURL, MFMediaType_Video,
    MFVideoArea, MFVideoFormat_NV12, MFVideoFormat_RGB32, MF_ACCESSMODE_READ,
    MF_BYTESTREAM_CONTENT_TYPE, MF_FILEFLAGS_NONE, MF_MT_DEFAULT_STRIDE, MF_MT_FRAME_RATE, MF_MT_FRAME_SIZE,
    MF_MT_MAJOR_TYPE, MF_MT_MINIMUM_DISPLAY_APERTURE, MF_MT_SUBTYPE,
    MF_OPENMODE_FAIL_IF_NOT_EXIST, MF_PD_DURATION, MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS,
    MF_SOURCE_READERF_ENDOFSTREAM, MF_SOURCE_READERF_ERROR, MF_SOURCE_READER_ALL_STREAMS,
    MF_SOURCE_READER_ANY_STREAM, MF_SOURCE_READER_D3D_MANAGER,
    MF_SOURCE_READER_ENABLE_ADVANCED_VIDEO_PROCESSING, MF_SOURCE_READER_FIRST_AUDIO_STREAM,
    MF_SOURCE_READER_FIRST_VIDEO_STREAM, MF_SOURCE_READER_MEDIASOURCE,
};
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows::core::{Error, GUID, HSTRING, Interface, w};

const VIDEO: u32 = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
const SOUND: u32 = MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32;

const EARLIER: i64 = 5 * SECOND;

#[derive(Clone, Debug, PartialEq)]
pub struct Details {
    pub width: u32,
    pub height: u32,
    pub rate: f64,
    pub length: Duration,
    pub codec: Option<Codec>,
    pub has_sound: bool,
}

pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

pub struct Shot {
    pub time: i64,
    pub sample: IMFSample,
}

unsafe impl Send for Shot {}
unsafe impl Send for Reader {}

impl Shot {
    pub fn length(&self) -> i64 {
        unsafe { self.sample.GetSampleDuration() }.unwrap_or(0)
    }
}

pub struct Reader {
    reader: IMFSourceReader,
    unread: Cell<usize>,
}

impl Reader {
    pub fn open(path: &Path, device: Option<&Device>) -> Result<Self> {
        let settings = attributes()?;
        unsafe {
            settings.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1)?;
            settings.SetUINT32(&MF_SOURCE_READER_ENABLE_ADVANCED_VIDEO_PROCESSING, 1)?;
            if let Some(device) = device {
                settings.SetUnknown(&MF_SOURCE_READER_D3D_MANAGER, &device.manager)?;
            }
            let reader = MFCreateSourceReaderFromURL(&HSTRING::from(path.as_os_str()), &settings)?;
            Ok(Self { reader, unread: Cell::new(0) })
        }
    }

    pub fn open_packed(path: &Path) -> Result<Self> {
        let path = HSTRING::from(path.as_os_str());
        unsafe {
            let stream = MFCreateFile(
                MF_ACCESSMODE_READ,
                MF_OPENMODE_FAIL_IF_NOT_EXIST,
                MF_FILEFLAGS_NONE,
                &path,
            )?;
            let kind = stream.cast::<IMFAttributes>()?;
            kind.SetString(&MF_BYTESTREAM_CONTENT_TYPE, w!("video/mp4"))?;
            let reader = MFCreateSourceReaderFromByteStream(&stream, None)?;
            Ok(Self { reader, unread: Cell::new(0) })
        }
    }

    pub fn of_source(source: &IMFMediaSource) -> Result<Self> {
        let settings = attributes()?;
        unsafe {
            settings.SetUINT32(&MF_SOURCE_READER_ENABLE_ADVANCED_VIDEO_PROCESSING, 1)?;
            let reader = MFCreateSourceReaderFromMediaSource(source, &settings)?;
            Ok(Self { reader, unread: Cell::new(0) })
        }
    }

    pub fn video_kinds(&self) -> Vec<IMFMediaType> {
        let kinds = (0..).map_while(|number| unsafe {
            self.reader.GetNativeMediaType(VIDEO, number).ok()
        });
        kinds.collect()
    }

    pub fn next_picture(&self, size: (u32, u32)) -> Result<Option<Picture>> {
        let Some(shot) = self.next_shot()? else {
            return Ok(None);
        };
        let mut picture = picture_of(&shot.sample, size)?;
        let kind = unsafe { self.reader.GetCurrentMediaType(VIDEO) }?;
        let stride = unsafe { kind.GetUINT32(&MF_MT_DEFAULT_STRIDE) }.unwrap_or(0);
        if stride.cast_signed() < 0 {
            turn_over(&mut picture);
        }
        Ok(Some(picture))
    }

    pub fn length(&self) -> Result<Duration> {
        let whole = MF_SOURCE_READER_MEDIASOURCE.0 as u32;
        let length = unsafe { self.reader.GetPresentationAttribute(whole, &MF_PD_DURATION) }?;
        Ok(Duration::from_nanos(u64::try_from(&length)? * 100))
    }

    pub fn has_sound(&self) -> bool {
        unsafe { self.reader.GetNativeMediaType(SOUND, 0) }.is_ok()
    }

    pub fn details(&self) -> Result<Details> {
        unsafe {
            let video = self.reader.GetNativeMediaType(VIDEO, 0)?;
            let (width, height) = shown_size(&video)?;
            let (frames, seconds) = halves(video.GetUINT64(&MF_MT_FRAME_RATE)?);
            Ok(Details {
                width,
                height,
                rate: f64::from(frames) / f64::from(seconds.max(1)),
                length: self.length()?,
                codec: Codec::of(video.GetGUID(&MF_MT_SUBTYPE)?),
                has_sound: self.has_sound(),
            })
        }
    }

    pub fn read_pictures(&self, size: (u32, u32)) -> Result<()> {
        self.read_video(MFVideoFormat_RGB32, Some(size))
    }

    pub fn keep_packed_video(&self) -> Result<IMFMediaType> {
        let kind = unsafe { self.reader.GetNativeMediaType(VIDEO, 0) }?;
        self.choose(VIDEO, &kind)?;
        Ok(kind)
    }

    pub fn read_frames(&self) -> Result<()> {
        self.read_video(MFVideoFormat_NV12, None)
    }

    pub fn read_sound(&self, kind: &IMFMediaType) -> Result<()> {
        self.choose(SOUND, kind)
    }

    pub fn go_to(&self, time: i64) -> Result<()> {
        let place = PROPVARIANT::from(time);
        unsafe { self.reader.SetCurrentPosition(&GUID::zeroed(), &place) }
    }

    pub fn first_shot_near(&self, time: i64) -> Result<Option<Shot>> {
        let mut start = time.max(0);
        loop {
            self.go_to(start)?;
            let shot = self.next_shot()?;
            if start == 0 || shot.as_ref().is_some_and(|shot| shot.time <= time) {
                return Ok(shot);
            }
            start = (start - EARLIER).max(0);
        }
    }

    pub fn next_shot(&self) -> Result<Option<Shot>> {
        self.next(VIDEO)
    }

    pub fn next_sound(&self) -> Result<Option<Shot>> {
        self.next(SOUND)
    }

    pub fn shot_at(&self, time: i64) -> Result<Option<Shot>> {
        self.shot_after(self.next_shot()?, time)
    }

    pub fn exact_shot(&self, time: i64) -> Result<Option<Shot>> {
        self.shot_after(self.first_shot_near(time)?, time)
    }

    fn shot_after(&self, mut next: Option<Shot>, time: i64) -> Result<Option<Shot>> {
        let mut found = None;
        while let Some(shot) = next {
            let is_enough = shot.time + shot.length() > time;
            found = Some(shot);
            if is_enough {
                break;
            }
            next = self.next_shot()?;
        }
        Ok(found)
    }

    fn read_video(&self, kind: GUID, size: Option<(u32, u32)>) -> Result<()> {
        unsafe {
            let media = MFCreateMediaType()?;
            media.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
            media.SetGUID(&MF_MT_SUBTYPE, &kind)?;
            if let Some((width, height)) = size {
                media.SetUINT64(&MF_MT_FRAME_SIZE, pair(width, height))?;
            }
            self.choose(VIDEO, &media)
        }
    }

    fn choose(&self, stream: u32, media: &IMFMediaType) -> Result<()> {
        let all = MF_SOURCE_READER_ALL_STREAMS.0 as u32;
        unsafe {
            self.reader.SetStreamSelection(all, false)?;
            self.reader.SetCurrentMediaType(stream, None, media)?;
            self.reader.SetStreamSelection(stream, true)
        }
    }

    pub fn keep_packed(&self) -> Result<Vec<IMFMediaType>> {
        let mut kinds = Vec::new();
        for stream in 0.. {
            let Ok(kind) = (unsafe { self.reader.GetNativeMediaType(stream, 0) }) else {
                break;
            };
            unsafe {
                self.reader.SetCurrentMediaType(stream, None, &kind)?;
                self.reader.SetStreamSelection(stream, true)?;
            }
            kinds.push(kind);
        }
        self.unread.set(kinds.len());
        Ok(kinds)
    }

    pub fn next_packed(&self) -> Result<Option<(u32, Shot)>> {
        let any = MF_SOURCE_READER_ANY_STREAM.0 as u32;
        while self.unread.get() > 0 {
            let (mut stream, mut flags, mut time, mut sample) = (0, 0, 0, None);
            let (stream_out, flags_out) = (Some(&raw mut stream), Some(&raw mut flags));
            let time_out = Some(&raw mut time);
            unsafe {
                self.reader.ReadSample(any, 0, stream_out, flags_out, time_out, Some(&mut sample))?;
            }
            if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                self.unread.set(self.unread.get() - 1);
            }
            if flags & MF_SOURCE_READERF_ERROR.0 as u32 != 0 {
                self.unread.set(0);
            }
            if let Some(sample) = sample {
                return Ok(Some((stream, Shot { time, sample })));
            }
        }
        Ok(None)
    }

    fn next(&self, stream: u32) -> Result<Option<Shot>> {
        let end = (MF_SOURCE_READERF_ENDOFSTREAM.0 | MF_SOURCE_READERF_ERROR.0) as u32;
        loop {
            let (mut flags, mut time, mut sample) = (0, 0, None);
            let (flags_out, time_out) = (Some(&raw mut flags), Some(&raw mut time));
            unsafe {
                self.reader.ReadSample(stream, 0, None, flags_out, time_out, Some(&mut sample))?;
            }
            if let Some(sample) = sample {
                return Ok(Some(Shot { time, sample }));
            }
            if flags & end != 0 {
                return Ok(None);
            }
        }
    }
}

fn shown_size(video: &IMFMediaType) -> Result<(u32, u32)> {
    let mut area = MFVideoArea::default();
    let length = size_of::<MFVideoArea>();
    unsafe {
        let content = std::slice::from_raw_parts_mut((&raw mut area).cast::<u8>(), length);
        let known = video.GetBlob(&MF_MT_MINIMUM_DISPLAY_APERTURE, content, None).is_ok();
        if known && area.Area.cx > 0 && area.Area.cy > 0 {
            return Ok((area.Area.cx as u32, area.Area.cy as u32));
        }
        Ok(halves(video.GetUINT64(&MF_MT_FRAME_SIZE)?))
    }
}

pub fn picture_of(sample: &IMFSample, (width, height): (u32, u32)) -> Result<Picture> {
    let mut pixels = bytes_of(sample, <[u8]>::to_vec)?;
    if pixels.len() < width as usize * height as usize * 4 {
        return Err(Error::empty());
    }
    pixels.truncate(width as usize * height as usize * 4);
    pixels.iter_mut().skip(3).step_by(4).for_each(|alpha| *alpha = 255);
    Ok(Picture { width, height, pixels })
}

fn turn_over(picture: &mut Picture) {
    let row = picture.width as usize * 4;
    let rows = picture.pixels.chunks_exact(row).rev();
    picture.pixels = rows.flatten().copied().collect();
}

pub fn bytes_of<T>(sample: &IMFSample, read: impl FnOnce(&[u8]) -> T) -> Result<T> {
    unsafe {
        let buffer = sample.ConvertToContiguousBuffer()?;
        let (mut data, mut length) = (std::ptr::null_mut(), 0);
        buffer.Lock(&mut data, None, Some(&mut length))?;
        let result = read(std::slice::from_raw_parts(data, length as usize));
        buffer.Unlock()?;
        Ok(result)
    }
}

pub fn ticks(time: Duration) -> i64 {
    (time.as_nanos() / (1_000_000_000 / SECOND as u128)) as i64
}
