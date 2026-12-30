use crate::Result;
use crate::com::ComSession;
use std::path::{Path, PathBuf};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoTaskMemFree, IPersistFile, STGM_READ,
};
use windows::Win32::UI::Shell::{
    BHID_EnumItems, FOLDERID_AppsFolder, IEnumShellItems, IShellItem, IShellLinkW, KF_FLAG_DEFAULT,
    SHCreateItemFromParsingName,
    SHGetKnownFolderItem, SIGDN, SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING, SLGP_RAWPATH, ShellLink,
};
use windows::core::{HSTRING, Interface};

pub(super) const APPS: &str = "shell:AppsFolder\\";
const LONGEST: usize = 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct App {
    pub name: String,
    pub target: String,
}

pub fn installed_apps() -> Vec<App> {
    let _com = ComSession::open(COINIT_APARTMENTTHREADED);
    let mut apps = read_apps().unwrap_or_default();
    apps.sort_by_cached_key(|app| app.name.to_lowercase());
    apps.dedup();
    apps
}

fn read_apps() -> Result<Vec<App>> {
    unsafe {
        let folder: IShellItem = SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None)?;
        let items: IEnumShellItems = folder.BindToHandler(None, &BHID_EnumItems)?;
        let mut apps = Vec::new();
        loop {
            let mut found = [None];
            if items.Next(&mut found, None).is_err() {
                break;
            }
            let [Some(item)] = found else {
                break;
            };
            let name = text(&item, SIGDN_NORMALDISPLAY);
            let id = text(&item, SIGDN_PARENTRELATIVEPARSING);
            if let (Some(name), Some(id)) = (name, id) {
                apps.push(App { name, target: format!("{APPS}{id}") });
            }
        }
        Ok(apps)
    }
}

unsafe fn text(item: &IShellItem, kind: SIGDN) -> Option<String> {
    unsafe {
        let text = item.GetDisplayName(kind).ok()?;
        let copy = text.to_string().ok().filter(|text| !text.is_empty());
        CoTaskMemFree(Some(text.0.cast()));
        copy
    }
}

pub(super) fn name_of(target: &str) -> Option<String> {
    let _com = ComSession::open(COINIT_APARTMENTTHREADED);
    unsafe {
        let item: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(target), None).ok()?;
        text(&item, SIGDN_NORMALDISPLAY)
    }
}

pub fn link_target(link: &Path) -> Option<PathBuf> {
    let _com = ComSession::open(COINIT_APARTMENTTHREADED);
    let mut path = [0; LONGEST];
    unsafe {
        let reader: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        let file: IPersistFile = reader.cast().ok()?;
        file.Load(&HSTRING::from(link), STGM_READ).ok()?;
        reader.GetPath(&mut path, std::ptr::null_mut(), SLGP_RAWPATH.0 as u32).ok()?;
    }
    let length = path.iter().position(|unit| *unit == 0).filter(|length| *length > 0)?;
    Some(String::from_utf16_lossy(&path[..length]).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apps_of_the_start_menu_are_listed() {
        let apps = installed_apps();
        assert!(apps.len() > 3);
        assert!(apps.iter().all(|app| app.target.starts_with(APPS) && !app.name.is_empty()));
    }
}
