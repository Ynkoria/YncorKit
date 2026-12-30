use crate::clock::SECOND;
use crate::media::attributes;
use crate::types::{SOUND_PACE, packed_sound, sound};
use crate::writer::Pair;
use crate::{Quality, Result};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use windows::Win32::Media::MediaFoundation::{
    IMFSample, IMFSinkWriter, MF_TRANSCODE_CONTAINERTYPE, MFCreateMemoryBuffer, MFCreateSample,
    MFCreateSinkWriterFromURL, MFTranscodeContainerType_FMPEG4,
};
use windows::core::HSTRING;

const ENDING: &str = ".m4a";

static APPS: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SoundKind {
    Computer,
    Microphone,
    App(&'static str),
}

impl SoundKind {
    pub const ALL: [Self; 2] = [Self::Computer, Self::Microphone];

    pub fn app(name: &str) -> Self {
        let mut known = APPS.lock().unwrap_or_else(PoisonError::into_inner);
        let found = known.iter().find(|known| **known == name).copied();
        Self::App(found.unwrap_or_else(|| {
            let kept: &'static str = Box::leak(name.to_owned().into_boxed_str());
            known.push(kept);
            kept
        }))
    }

    pub fn is_app(self) -> bool {
        matches!(self, Self::App(_))
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::App(name) => name,
            Self::Computer => "computer",
            Self::Microphone => "microphone",
        }
    }

    pub fn beside(self, video: &Path) -> PathBuf {
        let mut name = video.file_stem().unwrap_or_default().to_owned();
        name.push(format!(" {}{ENDING}", self.name()));
        video.with_file_name(name)
    }

    pub fn found_beside(video: &Path) -> Vec<(Self, PathBuf)> {
        let start = format!("{} ", video.file_stem().unwrap_or_default().to_string_lossy());
        let files = video.parent().and_then(|folder| fs::read_dir(folder).ok());
        let mut found: Vec<_> = files
            .into_iter()
            .flatten()
            .filter_map(|file| {
                let path = file.ok()?.path();
                let name = path.file_name()?.to_str()?.strip_prefix(&start)?.strip_suffix(ENDING)?;
                Some((Self::named(name)?, path))
            })
            .collect();
        found.sort_by_key(|(kind, _)| (kind.is_app(), kind.name()));
        found
    }

    fn named(name: &str) -> Option<Self> {
        let other = |kind: &Self| name.ends_with(&format!(" {}", kind.name()));
        let known = Self::ALL.into_iter().find(|kind| kind.name() == name);
        known.or_else(|| (!Self::ALL.iter().any(other)).then(|| Self::app(name)))
    }
}

pub struct SoundFile {
    sink: IMFSinkWriter,
    stream: u32,
}

impl SoundFile {
    pub fn create(path: &Path, quality: Quality) -> Result<Self> {
        let settings = attributes()?;
        unsafe {
            settings.SetGUID(&MF_TRANSCODE_CONTAINERTYPE, &MFTranscodeContainerType_FMPEG4)?;
            let path = HSTRING::from(path.as_os_str());
            let sink = MFCreateSinkWriterFromURL(&path, None, &settings)?;
            let stream = add_sound(&sink, quality)?;
            sink.BeginWriting()?;
            Ok(Self { sink, stream })
        }
    }

    pub fn write(&self, place: u64, sound: &[Pair]) -> Result<()> {
        write_sound(&self.sink, self.stream, place, sound)
    }

    pub fn finish(self) -> Result<()> {
        unsafe { self.sink.Finalize() }
    }
}

pub(crate) fn add_sound(sink: &IMFSinkWriter, quality: Quality) -> Result<u32> {
    unsafe {
        let stream = sink.AddStream(&packed_sound(quality)?)?;
        sink.SetInputMediaType(stream, &sound()?, None)?;
        Ok(stream)
    }
}

pub(crate) fn write_sound(
    sink: &IMFSinkWriter,
    stream: u32,
    place: u64,
    sound: &[Pair],
) -> Result<()> {
    if sound.is_empty() {
        return Ok(());
    }
    unsafe { sink.WriteSample(stream, &sample_of(place, sound)?) }
}

fn sample_of(place: u64, sound: &[Pair]) -> Result<IMFSample> {
    let time = |place: u64| place as i64 * SECOND / i64::from(SOUND_PACE);
    let length = size_of_val(sound) as u32;
    unsafe {
        let buffer = MFCreateMemoryBuffer(length)?;
        let mut target = std::ptr::null_mut();
        buffer.Lock(&mut target, None, None)?;
        std::ptr::copy_nonoverlapping(sound.as_ptr().cast(), target, length as usize);
        buffer.Unlock()?;
        buffer.SetCurrentLength(length)?;
        let sample = MFCreateSample()?;
        sample.AddBuffer(&buffer)?;
        sample.SetSampleTime(time(place))?;
        sample.SetSampleDuration(time(place + sound.len() as u64) - time(place))?;
        Ok(sample)
    }
}

#[cfg(test)]
mod tests {
    use super::SoundKind;
    use std::path::Path;

    #[test]
    fn sounds_are_named_after_their_video() {
        let found = SoundKind::ALL.map(|kind| kind.beside(Path::new("a/2026-12-24 10.5.mp4")));
        assert_eq!(found[0], Path::new("a/2026-12-24 10.5 computer.m4a"));
        assert_eq!(found[1], Path::new("a/2026-12-24 10.5 microphone.m4a"));
    }

    #[test]
    fn the_sounds_of_one_video_are_found() -> std::io::Result<()> {
        let folder = std::env::temp_dir().join(format!("yncorkit-sounds-{}", std::process::id()));
        std::fs::create_dir_all(&folder)?;
        let video = folder.join("a.mp4");
        let kinds = [SoundKind::Microphone, SoundKind::app("Discord"), SoundKind::app("osu!")];
        for path in kinds.map(|kind| kind.beside(&video)) {
            std::fs::write(path, "sound")?;
        }
        std::fs::write(folder.join("a 2 computer.m4a"), "another video")?;
        std::fs::write(folder.join("b Discord.m4a"), "another video")?;
        let found: Vec<_> = SoundKind::found_beside(&video).into_iter().map(|(kind, _)| kind).collect();
        std::fs::remove_dir_all(&folder)?;
        assert_eq!(found, kinds);
        Ok(())
    }
}
