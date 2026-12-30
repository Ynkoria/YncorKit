use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, REG_SZ, RRF_RT_REG_SZ, RegGetValueW, RegSetKeyValueW,
};
use windows::core::{HSTRING, Result};

pub(crate) fn machine_text(key: &str, name: &str) -> Result<String> {
    let (key, name) = (HSTRING::from(key), HSTRING::from(name));
    let mut text = [0_u16; 512];
    let mut size = size_of_val(&text) as u32;
    unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            &key,
            &name,
            RRF_RT_REG_SZ,
            None,
            Some(text.as_mut_ptr().cast()),
            Some(&mut size),
        )
        .ok()?;
    }
    let end = text.iter().position(|unit| *unit == 0).unwrap_or(text.len());
    Ok(String::from_utf16_lossy(&text[..end]))
}

pub(crate) fn set_user_text(key: &str, name: &str, text: &str) -> Result<()> {
    let (key, name) = (HSTRING::from(key), HSTRING::from(name));
    let units: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            &key,
            &name,
            REG_SZ.0,
            Some(units.as_ptr().cast()),
            size_of_val(&units[..]) as u32,
        )
        .ok()
    }
}
