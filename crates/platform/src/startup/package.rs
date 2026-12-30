use std::path::PathBuf;
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::Storage::Packaging::Appx::{
    ClosePackageInfo, GetPackageApplicationIds, GetPackagePathByFullName,
    GetPackagesByPackageFamily, OpenPackageInfoByFullName,
};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{IShellItem, SHCreateItemFromParsingName, SIGDN_NORMALDISPLAY};
use windows::core::{HSTRING, PCWSTR, PWSTR};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Package {
    pub name: String,
    pub folder: PathBuf,
}

impl Package {
    pub fn find(family: &str) -> Option<Self> {
        let full_name = full_name(family)?;
        Some(Self {
            name: app_id(&full_name).and_then(|id| display_name(&id))?,
            folder: folder(&full_name)?,
        })
    }
}

fn full_name(family: &str) -> Option<HSTRING> {
    let family = HSTRING::from(family);
    let (mut count, mut length) = (0, 0);
    let _ = unsafe { GetPackagesByPackageFamily(&family, &mut count, None, &mut length, None) };
    if count == 0 {
        return None;
    }
    let mut names = vec![PWSTR::null(); count as usize];
    let mut text = vec![0_u16; length as usize];
    let result = unsafe {
        GetPackagesByPackageFamily(
            &family,
            &mut count,
            Some(names.as_mut_ptr()),
            &mut length,
            Some(PWSTR(text.as_mut_ptr())),
        )
    };
    let name = names.first().filter(|name| result == ERROR_SUCCESS && !name.is_null())?;
    Some(unsafe { name.to_hstring() })
}

fn folder(full_name: &HSTRING) -> Option<PathBuf> {
    let mut length = 0;
    let _ = unsafe { GetPackagePathByFullName(full_name, &mut length, None) };
    let mut path = vec![0_u16; length as usize];
    let target = Some(PWSTR(path.as_mut_ptr()));
    let result = unsafe { GetPackagePathByFullName(full_name, &mut length, target) };
    let end = path.iter().position(|unit| *unit == 0)?;
    (result == ERROR_SUCCESS && end > 0).then(|| String::from_utf16_lossy(&path[..end]).into())
}

fn app_id(full_name: &HSTRING) -> Option<HSTRING> {
    let mut package = std::ptr::null_mut();
    if unsafe { OpenPackageInfoByFullName(full_name, None, &mut package) } != ERROR_SUCCESS {
        return None;
    }
    let (mut length, mut count) = (0, 0);
    let _ = unsafe { GetPackageApplicationIds(package, &mut length, None, Some(&mut count)) };
    let mut ids = vec![0_u64; (length as usize).div_ceil(size_of::<u64>())];
    let target = Some(ids.as_mut_ptr().cast());
    let result = unsafe { GetPackageApplicationIds(package, &mut length, target, Some(&mut count)) };
    let _ = unsafe { ClosePackageInfo(package) };
    if result != ERROR_SUCCESS || count == 0 || ids.is_empty() {
        return None;
    }
    let first = unsafe { ids.as_ptr().cast::<PCWSTR>().read() };
    (!first.is_null()).then(|| unsafe { first.to_hstring() })
}

fn display_name(app_id: &HSTRING) -> Option<String> {
    let path = HSTRING::from(format!("shell:AppsFolder\\{app_id}"));
    unsafe {
        let item: IShellItem = SHCreateItemFromParsingName(&path, None).ok()?;
        let text = item.GetDisplayName(SIGDN_NORMALDISPLAY).ok()?;
        let name = text.to_hstring().to_string();
        CoTaskMemFree(Some(text.0.cast()));
        Some(name)
    }
}
