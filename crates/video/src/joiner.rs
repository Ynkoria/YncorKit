use crate::Result;
use crate::clock::SECOND;
use crate::media::attributes;
use crate::reader::Reader;
use crate::sound_file::{add_sound, write_sound};
use crate::writer::Pair;
use crate::{Quality, reader::Shot};
use std::path::Path;
use windows::Win32::Media::MediaFoundation::{
    IMFSample, IMFSinkWriter, MF_SINK_WRITER_DISABLE_THROTTLING, MF_TRANSCODE_CONTAINERTYPE,
    MFCreateSinkWriterFromURL, MFSampleExtension_DecodeTimestamp, MFTranscodeContainerType_MPEG4,
};
use windows::core::HSTRING;

pub struct Joiner {
    sink: IMFSinkWriter,
    picture: u32,
    sound: Option<u32>,
}

impl Joiner {
    pub fn create(path: &Path, like: &Reader, sound: Option<Quality>) -> Result<Self> {
        let settings = attributes()?;
        let kind = like.keep_packed_video()?;
        unsafe {
            settings.SetGUID(&MF_TRANSCODE_CONTAINERTYPE, &MFTranscodeContainerType_MPEG4)?;
            settings.SetUINT32(&MF_SINK_WRITER_DISABLE_THROTTLING, 1)?;
            let path = HSTRING::from(path.as_os_str());
            let sink = MFCreateSinkWriterFromURL(&path, None, &settings)?;
            let picture = sink.AddStream(&kind)?;
            sink.SetInputMediaType(picture, &kind, None)?;
            let sound = sound.map(|quality| add_sound(&sink, quality)).transpose()?;
            sink.BeginWriting()?;
            Ok(Self { sink, picture, sound })
        }
    }

    pub fn write_packed(&self, shot: &Shot, later: i64) -> Result<()> {
        move_later(&shot.sample, shot.time, later)?;
        unsafe { self.sink.WriteSample(self.picture, &shot.sample) }
    }

    pub fn write_sound(&self, place: u64, sound: &[Pair]) -> Result<()> {
        self.sound.map_or(Ok(()), |stream| write_sound(&self.sink, stream, place, sound))
    }

    pub fn finish(self) -> Result<()> {
        unsafe { self.sink.Finalize() }
    }
}

fn move_later(sample: &IMFSample, time: i64, later: i64) -> Result<()> {
    unsafe {
        sample.SetSampleTime(time + later)?;
        if let Ok(decoded) = sample.GetUINT64(&MFSampleExtension_DecodeTimestamp) {
            let decoded = (decoded.cast_signed() + later).cast_unsigned();
            sample.SetUINT64(&MFSampleExtension_DecodeTimestamp, decoded)?;
        }
    }
    Ok(())
}

pub fn time_of(frame: u64, rate: u32) -> i64 {
    frame as i64 * SECOND / i64::from(rate.max(1))
}
