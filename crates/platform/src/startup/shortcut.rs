use std::path::{Path, PathBuf};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, IPersistFile, STGM_READ};
use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
use windows::core::{HSTRING, Interface};

const MAX_PATH_LENGTH: usize = 1024;

pub fn target(file: &Path) -> Option<PathBuf> {
    if !file.extension()?.eq_ignore_ascii_case("lnk") {
        return None;
    }
    let mut path = [0_u16; MAX_PATH_LENGTH];
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        link.cast::<IPersistFile>().ok()?.Load(&HSTRING::from(file), STGM_READ).ok()?;
        link.GetPath(&mut path, std::ptr::null_mut(), 0).ok()?;
    }
    let end = path.iter().position(|unit| *unit == 0)?;
    (end > 0).then(|| String::from_utf16_lossy(&path[..end]).into())
}
