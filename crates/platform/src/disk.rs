use crate::Result;
use windows::Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives};
use windows::Win32::System::WindowsProgramming::DRIVE_FIXED;
use windows::core::HSTRING;

#[derive(Clone, Copy, Debug)]
pub struct DiskSpace {
    pub free: u64,
    pub total: u64,
}

pub fn windows_drive() -> String {
    std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_owned())
}

pub fn fixed_drives() -> Vec<String> {
    let present = unsafe { GetLogicalDrives() };
    let letters = ('A'..='Z').enumerate().filter(|(place, _)| present >> place & 1 == 1);
    let drives = letters.map(|(_, letter)| format!("{letter}:"));
    drives.filter(|drive| unsafe { GetDriveTypeW(&HSTRING::from(format!("{drive}\\"))) } == DRIVE_FIXED).collect()
}

pub fn disk_space(drive: &str) -> Result<DiskSpace> {
    let root = HSTRING::from(format!("{drive}\\"));
    let (mut free, mut total) = (0, 0);
    unsafe { GetDiskFreeSpaceExW(&root, None, Some(&mut total), Some(&mut free)) }?;
    Ok(DiskSpace { free, total })
}
