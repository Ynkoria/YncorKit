use std::fs::{File, Metadata, OpenOptions, self};
use std::io::ErrorKind;
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::Storage::FileSystem::{
    DELETE, FILE_ATTRIBUTE_OFFLINE, FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS,
    FILE_ATTRIBUTE_RECALL_ON_OPEN, FILE_ATTRIBUTE_REPARSE_POINT, FILE_DISPOSITION_INFO,
    FILE_FLAG_OPEN_REPARSE_POINT, FILE_READ_ATTRIBUTES, FileDispositionInfo,
    GETFINALPATHNAMEBYHANDLE_FLAGS, GetFinalPathNameByHandleW, SetFileInformationByHandle,
};

const SHARING_VIOLATION: i32 = 32;
const LOCK_VIOLATION: i32 = 33;
const MAX_PATH_LENGTH: usize = 32768;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoundFile {
    pub path: PathBuf,
    pub size: u64,
    pub modified: SystemTime,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Skipped {
    InUse,
    Changed,
    Missing,
    Denied,
    NoRoomInBin,
}

pub fn is_link(details: &Metadata) -> bool {
    details.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0
}

pub fn is_real_folder(details: &Metadata) -> bool {
    details.is_dir() && !is_link(details)
}

pub fn is_local_file(details: &Metadata) -> bool {
    let online = FILE_ATTRIBUTE_OFFLINE | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS
        | FILE_ATTRIBUTE_RECALL_ON_OPEN;
    details.is_file() && !is_link(details) && details.file_attributes() & online.0 == 0
}

pub fn is_locked(path: &Path) -> bool {
    let result = OpenOptions::new().read(true).share_mode(0).open(path);
    result.is_err_and(|error| error.kind() != ErrorKind::NotFound)
}

pub fn delete(found: &FoundFile, root: &Path) -> Result<(), Skipped> {
    let file = open_unchanged(found, root)?;
    let information = FILE_DISPOSITION_INFO { DeleteFile: true };
    unsafe {
        SetFileInformationByHandle(
            HANDLE(file.as_raw_handle()),
            FileDispositionInfo,
            (&raw const information).cast(),
            size_of::<FILE_DISPOSITION_INFO>() as u32,
        )
    }
    .map_err(|_| Skipped::Denied)
}

pub fn open_unchanged(found: &FoundFile, root: &Path) -> Result<File, Skipped> {
    let file = OpenOptions::new()
        .access_mode(DELETE.0 | FILE_READ_ATTRIBUTES.0)
        .share_mode(0)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT.0)
        .open(&found.path)
        .map_err(|error| match error.raw_os_error() {
            Some(SHARING_VIOLATION | LOCK_VIOLATION) => Skipped::InUse,
            _ if error.kind() == ErrorKind::NotFound => Skipped::Missing,
            _ => Skipped::Denied,
        })?;
    let details = file.metadata().map_err(|_| Skipped::Denied)?;
    let unchanged = is_local_file(&details)
        && details.len() == found.size
        && details.modified().is_ok_and(|time| time == found.modified);
    if unchanged && is_inside(&file, root) {
        Ok(file)
    } else {
        Err(Skipped::Changed)
    }
}

fn is_inside(file: &File, root: &Path) -> bool {
    let Ok(root) = fs::canonicalize(root) else {
        return false;
    };
    final_path(file).is_some_and(|path| path != root && path.starts_with(root))
}

fn final_path(file: &File) -> Option<PathBuf> {
    let mut buffer = vec![0; MAX_PATH_LENGTH];
    let handle = HANDLE(file.as_raw_handle());
    let flags = GETFINALPATHNAMEBYHANDLE_FLAGS(0);
    let length = unsafe { GetFinalPathNameByHandleW(handle, &mut buffer, flags) } as usize;
    let text = buffer.get(..length).filter(|text| !text.is_empty())?;
    Some(String::from_utf16(text).ok()?.into())
}
