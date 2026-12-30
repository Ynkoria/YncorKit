use crate::file::{is_local_file, is_real_folder};
use std::fs;
use std::path::Path;
use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, ERROR_FILE_EXISTS, E_ACCESSDENIED};
use windows::Win32::Storage::FileSystem::{
    CopyFileW, MOVEFILE_COPY_ALLOWED, MOVEFILE_WRITE_THROUGH, MoveFileExW,
};
use windows::core::{Error, HSTRING};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    NameTaken,
    NotAllowed,
}

pub fn move_to(from: &Path, to: &Path) -> Result<(), Refused> {
    check(from, to)?;
    let flags = MOVEFILE_COPY_ALLOWED | MOVEFILE_WRITE_THROUGH;
    unsafe { MoveFileExW(&HSTRING::from(from), &HSTRING::from(to), flags) }.map_err(reason)
}

pub fn copy_to(from: &Path, to: &Path) -> Result<(), Refused> {
    check(from, to)?;
    unsafe { CopyFileW(&HSTRING::from(from), &HSTRING::from(to), true) }.map_err(reason)
}

fn check(from: &Path, to: &Path) -> Result<(), Refused> {
    let file = fs::symlink_metadata(from).map_err(|_| Refused::NotAllowed)?;
    let folder = to.parent().and_then(|folder| fs::symlink_metadata(folder).ok());
    if !is_local_file(&file) || !folder.is_some_and(|folder| is_real_folder(&folder)) {
        return Err(Refused::NotAllowed);
    }
    if fs::symlink_metadata(to).is_ok() {
        return Err(Refused::NameTaken);
    }
    Ok(())
}

fn reason(error: Error) -> Refused {
    let taken = [ERROR_ALREADY_EXISTS, ERROR_FILE_EXISTS].map(|code| code.to_hresult());
    if error.code() != E_ACCESSDENIED && taken.contains(&error.code()) {
        Refused::NameTaken
    } else {
        Refused::NotAllowed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_never_written_over() {
        let folder = std::env::temp_dir().join(format!("yncorkit-transfer-{}", std::process::id()));
        assert!(fs::create_dir_all(folder.join("inside")).is_ok());
        let (first, second) = (folder.join("a.txt"), folder.join("inside").join("a.txt"));
        assert!(fs::write(&first, "first").is_ok() && fs::write(&second, "second").is_ok());
        assert_eq!(move_to(&first, &second), Err(Refused::NameTaken));
        assert_eq!(copy_to(&first, &second), Err(Refused::NameTaken));
        assert_eq!(fs::read_to_string(&second).ok().as_deref(), Some("second"));
        let free = folder.join("inside").join("b.txt");
        assert_eq!(copy_to(&first, &free), Ok(()));
        assert_eq!(move_to(&free, &folder.join("c.txt")), Ok(()));
        assert!(!free.exists() && folder.join("c.txt").exists());
        assert_eq!(move_to(&folder.join("inside"), &folder.join("d")), Err(Refused::NotAllowed));
        let _ = fs::remove_dir_all(&folder);
    }
}
