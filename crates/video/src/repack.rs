use crate::{Codec, Result};
use crate::clock::SECOND;
use crate::media::{MediaSession, attributes};
use crate::reader::{Reader, ticks};
use crate::room::has_room;
use crate::trim::{copy_start, readable_length};
use std::fs::{self, OpenOptions};
use std::path::Path;
use windows::Win32::Foundation::{ERROR_DISK_FULL, ERROR_FILE_CORRUPT};
use windows::Win32::Media::MediaFoundation::{
    IMFSinkWriter, MF_E_UNSUPPORTED_BYTESTREAM_TYPE, MF_MT_SUBTYPE,
    MF_TRANSCODE_CONTAINERTYPE, MFCreateSinkWriterFromURL,
    MFTranscodeContainerType_MPEG4,
};
use windows::core::{Error, HSTRING};

const PART: &str = "part";
const TRIMMED: &str = "trimmed";
const TOLERANCE: i64 = SECOND / 2;

pub fn repack(path: &Path) -> Result<bool> {
    let _session = MediaSession::open()?;
    match Reader::open_packed(path) {
        Err(error) if error.code() == MF_E_UNSUPPORTED_BYTESTREAM_TYPE => return Ok(false),
        _ => {}
    }
    let size = fs::metadata(path)?.len();
    let readable = readable_length(path)?;
    if readable == size {
        return renew(path, path, size).map(|()| true);
    }
    if !has_room(path.parent(), size + readable) {
        return Err(ERROR_DISK_FULL.into());
    }
    let trimmed = path.with_extension(TRIMMED);
    let copied = copy_start(path, &trimmed, readable).map_err(Error::from);
    let result = copied.and_then(|()| renew(&trimmed, path, readable));
    let _ = fs::remove_file(&trimmed);
    result.map(|()| true)
}

fn renew(source: &Path, target: &Path, size: u64) -> Result<()> {
    let reader = Reader::open_packed(source)?;
    if !has_room(target.parent(), size) {
        return Err(ERROR_DISK_FULL.into());
    }
    let whole = reader.length().map_or(0, ticks);
    let part = target.with_extension(PART);
    let copied = copy(&reader, &part);
    drop(reader);
    let result = copied.and_then(|end| {
        check(&part, end.max(whole))?;
        Ok(fs::rename(&part, target)?)
    });
    if result.is_err() {
        let _ = fs::remove_file(&part);
    }
    result
}

fn copy(reader: &Reader, target: &Path) -> Result<i64> {
    let settings = attributes()?;
    let sink: IMFSinkWriter = unsafe {
        settings.SetGUID(&MF_TRANSCODE_CONTAINERTYPE, &MFTranscodeContainerType_MPEG4)?;
        MFCreateSinkWriterFromURL(&HSTRING::from(target.as_os_str()), None, &settings)?
    };
    let mut codecs = Vec::new();
    for kind in reader.keep_packed()? {
        unsafe {
            codecs.push(Codec::of(kind.GetGUID(&MF_MT_SUBTYPE)?));
            let stream = sink.AddStream(&kind)?;
            sink.SetInputMediaType(stream, &kind, None)?;
        }
    }
    unsafe { sink.BeginWriting() }?;
    let mut end = None;
    while let Some((stream, shot)) = reader.next_packed()? {
        if let Some(codec) = codecs.get(stream as usize).copied().flatten() {
            shot.leave_out_false_key(codec)?;
        }
        unsafe { sink.WriteSample(stream, &shot.sample) }?;
        end = end.max(Some(shot.time));
    }
    let end = end.ok_or(ERROR_FILE_CORRUPT)?;
    unsafe { sink.Finalize() }?;
    Ok(end)
}

fn check(part: &Path, end: i64) -> Result<()> {
    OpenOptions::new().write(true).open(part)?.sync_all()?;
    let reader = Reader::open_packed(part)?;
    let length = ticks(reader.length()?);
    reader.keep_packed()?;
    reader.go_to((end - TOLERANCE).max(0))?;
    let has_end = reader.next_packed()?.is_some();
    if has_end && length + TOLERANCE >= end {
        Ok(())
    } else {
        Err(ERROR_FILE_CORRUPT.into())
    }
}
