use std::path::Path;
use windows::Win32::Storage::FileSystem::{
    GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW,
};
use windows::Win32::System::Environment::ExpandEnvironmentStringsW;
use windows::core::{HSTRING, w};

const ENGLISH: (u16, u16) = (0x0409, 0x04b0);

pub fn expand(text: &str) -> String {
    let text = HSTRING::from(text);
    let length = unsafe { ExpandEnvironmentStringsW(&text, None) } as usize;
    let mut expanded = vec![0_u16; length];
    let written = unsafe { ExpandEnvironmentStringsW(&text, Some(&mut expanded)) } as usize;
    if written == 0 || written > length {
        return text.to_string();
    }
    String::from_utf16_lossy(&expanded[..written - 1])
}

pub fn description(program: &Path) -> Option<String> {
    let path = HSTRING::from(program);
    let length = unsafe { GetFileVersionInfoSizeW(&path, None) };
    if length == 0 {
        return None;
    }
    let mut block = vec![0_u32; (length as usize).div_ceil(size_of::<u32>())];
    unsafe { GetFileVersionInfoW(&path, None, length, block.as_mut_ptr().cast()) }.ok()?;
    let (language, page) = language(&block).unwrap_or(ENGLISH);
    ["FileDescription", "ProductName"]
        .iter()
        .find_map(|name| text(&block, &format!("\\StringFileInfo\\{language:04x}{page:04x}\\{name}")))
}

fn language(block: &[u32]) -> Option<(u16, u16)> {
    let (mut data, mut length) = (std::ptr::null_mut(), 0);
    let name = w!("\\VarFileInfo\\Translation");
    let found = unsafe { VerQueryValueW(block.as_ptr().cast(), name, &mut data, &mut length) };
    (found.as_bool() && length as usize >= size_of::<u32>() && !data.is_null()).then(|| {
        let pair = unsafe { data.cast::<[u16; 2]>().read_unaligned() };
        (pair[0], pair[1])
    })
}

fn text(block: &[u32], name: &str) -> Option<String> {
    let (mut data, mut length) = (std::ptr::null_mut(), 0);
    let name = HSTRING::from(name);
    let found = unsafe { VerQueryValueW(block.as_ptr().cast(), &name, &mut data, &mut length) };
    if !found.as_bool() || data.is_null() || length == 0 {
        return None;
    }
    let units = unsafe { std::slice::from_raw_parts(data.cast::<u16>(), length as usize) };
    let end = units.iter().position(|unit| *unit == 0).unwrap_or(units.len());
    let text = String::from_utf16_lossy(&units[..end]).trim().to_owned();
    (!text.is_empty()).then_some(text)
}
