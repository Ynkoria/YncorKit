use crate::Result;
use crate::registry::number;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use super::size;
use windows::Win32::Foundation::E_INVALIDARG;
use windows::Win32::Storage::FileSystem::{GetVolumeNameForVolumeMountPointW, GetVolumePathNameW};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
use windows::core::{HSTRING, PCWSTR};

const SETTINGS: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\BitBucket\\Volume";
const POLICIES: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Policies\\Explorer";
const MEGABYTE: u64 = 1024 * 1024;
const MAX_PATH_LENGTH: usize = 32768;
const VOLUME_NAME_LENGTH: usize = 64;

pub fn has_room(path: &Path, bytes: u64) -> bool {
    let Ok((root, volume)) = volume(path) else {
        return false;
    };
    let settings = format!("{SETTINGS}\\{volume}");
    let read = |name| number(HKEY_CURRENT_USER, &settings, name);
    let turned_off = [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE]
        .into_iter()
        .any(|key| number(key, POLICIES, "NoRecycleFiles").is_some_and(|value| value != 0));
    let (Some(capacity), Some(0), Ok(used)) =
        (read("MaxCapacity"), read("NukeOnDelete"), size(Some(&root)))
    else {
        return false;
    };
    !turned_off && used.bytes.saturating_add(bytes) <= u64::from(capacity) * MEGABYTE
}

fn volume(path: &Path) -> Result<(HSTRING, String)> {
    let path: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut root = vec![0; MAX_PATH_LENGTH];
    let mut name = [0; VOLUME_NAME_LENGTH];
    unsafe {
        GetVolumePathNameW(PCWSTR(path.as_ptr()), &mut root)?;
        GetVolumeNameForVolumeMountPointW(PCWSTR(root.as_ptr()), &mut name)?;
    }
    let name = String::from_utf16_lossy(&name);
    let start = name.find('{').ok_or(E_INVALIDARG)?;
    let end = name.find('}').ok_or(E_INVALIDARG)?;
    let root = unsafe { PCWSTR(root.as_ptr()).to_hstring() };
    Ok((root, name[start..=end].to_owned()))
}
