use super::link_target;
use crate::folders;
use crate::registry::{View, values};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES;
use windows::Win32::System::Registry::HKEY_CURRENT_USER;
use windows::Win32::UI::Shell::{SHFILEINFOW, SHGFI_DISPLAYNAME, SHGetFileInfoW};
use windows::core::HSTRING;

const FOLDER: &str = r"Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar";
const ORDER: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Taskband";
const FAVORITES: &str = "Favorites";
const EXPLORER: &str = "File Explorer";
const MOST: usize = 40;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowsPin {
    pub name: String,
    pub link: PathBuf,
    pub program: Option<PathBuf>,
}

fn folder() -> Option<PathBuf> {
    Some(folders::roaming().ok()?.join(FOLDER))
}

pub fn windows_pins_changed() -> Option<SystemTime> {
    fs::metadata(folder()?).ok()?.modified().ok()
}

pub fn windows_pins() -> Vec<WindowsPin> {
    let Some(files) = folder().and_then(|folder| fs::read_dir(folder).ok()) else {
        return Vec::new();
    };
    let is_link = |path: &PathBuf| path.extension().is_some_and(|kind| kind.eq_ignore_ascii_case("lnk"));
    let mut links: Vec<_> = files.flatten().map(|file| file.path()).filter(is_link).take(MOST).collect();
    let order = values(HKEY_CURRENT_USER, ORDER, View::Wide).into_iter().find(|value| value.name == FAVORITES);
    let order = order.map(|value| value.data).unwrap_or_default();
    links.sort_by_cached_key(|link| place_in(&order, link));
    links.into_iter().map(pin_of).collect()
}

fn pin_of(link: PathBuf) -> WindowsPin {
    let stem = link.file_stem().map_or_else(String::new, |stem| stem.to_string_lossy().into_owned());
    let explorer = || {
        let program = folders::windows().ok()?.join("explorer.exe");
        (stem == EXPLORER).then_some(program)
    };
    let program = link_target(&link).or_else(explorer);
    WindowsPin { name: shown_name(&link).unwrap_or(stem), link, program }
}

fn shown_name(link: &Path) -> Option<String> {
    let mut about = SHFILEINFOW::default();
    let size = size_of::<SHFILEINFOW>() as u32;
    let none = FILE_FLAGS_AND_ATTRIBUTES::default();
    let is_read = unsafe { SHGetFileInfoW(&HSTRING::from(link), none, Some(&mut about), size, SHGFI_DISPLAYNAME) };
    let length = about.szDisplayName.iter().position(|unit| *unit == 0).filter(|length| *length > 0)?;
    let name = String::from_utf16_lossy(&about.szDisplayName[..length]);
    let name = name.strip_suffix(".lnk").map(str::to_owned).unwrap_or(name);
    (is_read != 0).then_some(name)
}

fn place_in(order: &[u8], link: &Path) -> usize {
    let name = link.file_name().map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    let name: Vec<u8> = name.encode_utf16().flat_map(u16::to_le_bytes).collect();
    if name.is_empty() {
        return usize::MAX;
    }
    order.windows(name.len()).position(|part| part == name).unwrap_or(usize::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pins_follow_the_order_of_windows() {
        let order: Vec<u8> = "..B.lnk..A.lnk..".encode_utf16().flat_map(u16::to_le_bytes).collect();
        let mut links = ["A.lnk", "C.lnk", "B.lnk"].map(PathBuf::from);
        links.sort_by_cached_key(|link| place_in(&order, link));
        assert_eq!(links, ["B.lnk", "A.lnk", "C.lnk"].map(PathBuf::from));
    }

    #[test]
    fn every_pin_has_a_name() {
        assert!(windows_pins().iter().all(|pin| !pin.name.is_empty() && !pin.name.ends_with(".lnk")));
    }
}
