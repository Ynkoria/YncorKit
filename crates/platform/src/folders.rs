use crate::Result;
use std::path::PathBuf;
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::Storage::Packaging::Appx::{
    GetCurrentPackageFamilyName, PACKAGE_FAMILY_NAME_MAX_LENGTH,
};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{
    FOLDERID_CommonPrograms, FOLDERID_CommonStartup, FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads,
    FOLDERID_LocalAppData, FOLDERID_LocalAppDataLow, FOLDERID_Music, FOLDERID_Pictures,
    FOLDERID_ProgramFiles, FOLDERID_ProgramFilesX86, FOLDERID_Programs, FOLDERID_RoamingAppData, FOLDERID_Startup,
    FOLDERID_Videos, FOLDERID_Windows, KF_FLAG_DEFAULT, SHGetKnownFolderPath,
};
use windows::core::{GUID, PWSTR};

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

pub fn startup() -> Result<PathBuf> {
    folder(&FOLDERID_Startup)
}

pub fn common_startup() -> Result<PathBuf> {
    folder(&FOLDERID_CommonStartup)
}

pub fn programs() -> Vec<PathBuf> {
    let ids = [FOLDERID_ProgramFiles, FOLDERID_ProgramFilesX86];
    ids.iter().filter_map(|id| folder(id).ok()).collect()
}

pub fn start_menu() -> Vec<PathBuf> {
    let ids = [FOLDERID_Programs, FOLDERID_CommonPrograms];
    ids.iter().filter_map(|id| folder(id).ok()).collect()
}

pub fn downloads() -> Result<PathBuf> {
    folder(&FOLDERID_Downloads)
}

pub fn desktop() -> Result<PathBuf> {
    folder(&FOLDERID_Desktop)
}

pub fn documents() -> Result<PathBuf> {
    folder(&FOLDERID_Documents)
}

pub fn pictures() -> Result<PathBuf> {
    folder(&FOLDERID_Pictures)
}

pub fn music() -> Result<PathBuf> {
    folder(&FOLDERID_Music)
}

pub fn videos() -> Result<PathBuf> {
    folder(&FOLDERID_Videos)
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
    match package_family() {
        Some(family) => Ok(local()?.join("Packages").join(family).join("LocalState")),
        None => Ok(roaming()?.join(NAME)),
    }
}

fn package_family() -> Option<String> {
    let mut name = [0u16; PACKAGE_FAMILY_NAME_MAX_LENGTH as usize + 1];
    let mut length = name.len() as u32;
    let result = unsafe {
        GetCurrentPackageFamilyName(&mut length, Some(PWSTR(name.as_mut_ptr())))
    };
    if result != ERROR_SUCCESS {
        return None;
    }
    let end = name.iter().position(|unit| *unit == 0)?;
    String::from_utf16(&name[..end]).ok()
}

fn folder(id: &GUID) -> Result<PathBuf> {
    let text = unsafe { SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None) }?;
    let path = unsafe { text.to_hstring() }.to_os_string();
    unsafe { CoTaskMemFree(Some(text.0.cast())) };
    Ok(path.into())
}
