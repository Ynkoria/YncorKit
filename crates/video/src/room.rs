use std::path::Path;
use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows::core::HSTRING;

const LEAST: u64 = 300 * 1024 * 1024;

pub fn is_full(folder: Option<&Path>) -> bool {
    !has_room(folder, 0)
}

pub fn has_room(folder: Option<&Path>, size: u64) -> bool {
    folder.and_then(free_room).is_none_or(|free| free >= size.saturating_add(LEAST))
}

pub fn free_room(folder: &Path) -> Option<u64> {
    let mut free = 0;
    let folder = HSTRING::from(folder.as_os_str());
    unsafe { GetDiskFreeSpaceExW(&folder, Some(&mut free), None, None) }.ok()?;
    Some(free)
}
