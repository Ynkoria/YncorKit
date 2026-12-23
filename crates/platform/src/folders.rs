use crate::Result;
use std::path::PathBuf;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{
    FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_LocalAppData,
    FOLDERID_LocalAppDataLow, FOLDERID_Music, FOLDERID_Pictures, FOLDERID_RoamingAppData,
    FOLDERID_Videos, FOLDERID_Windows, KF_FLAG_DEFAULT, SHGetKnownFolderPath,
};
use windows::core::GUID;

const NAME: &str = "YncorKit";

pub fn local() -> Result<PathBuf> {
    folder(&FOLDERID_LocalAppData)
}

pub fn local_low() -> Result<PathBuf> {
    folder(&FOLDERID_LocalAppDataLow)
}

pub fn roaming() -> Result<PathBuf> {
    folder(&FOLDERID_RoamingAppData)
}

pub fn windows() -> Result<PathBuf> {
    folder(&FOLDERID_Windows)
}

pub fn downloads() -> Result<PathBuf> {
    folder(&FOLDERID_Downloads)
}

pub fn personal() -> Vec<PathBuf> {
    [
        FOLDERID_Downloads,
        FOLDERID_Desktop,
        FOLDERID_Documents,
        FOLDERID_Videos,
        FOLDERID_Music,
        FOLDERID_Pictures,
    ]
    .iter()
    .filter_map(|id| folder(id).ok())
    .collect()
}

pub fn app_data() -> Result<PathBuf> {
    Ok(roaming()?.join(NAME))
}

fn folder(id: &GUID) -> Result<PathBuf> {
    let text = unsafe { SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None) }?;
    let path = unsafe { text.to_hstring() }.to_os_string();
    unsafe { CoTaskMemFree(Some(text.0.cast())) };
    Ok(path.into())
}
