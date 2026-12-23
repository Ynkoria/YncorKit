use crate::Result;
use windows::Win32::Globalization::{GetUserPreferredUILanguages, MUI_LANGUAGE_NAME};
use windows::core::PWSTR;

pub fn preferred_language() -> Result<String> {
    let (mut count, mut length) = (0, 0);
    let flags = MUI_LANGUAGE_NAME;
    unsafe { GetUserPreferredUILanguages(flags, &mut count, None, &mut length) }?;
    let mut buffer = vec![0u16; length as usize];
    let names = Some(PWSTR(buffer.as_mut_ptr()));
    unsafe { GetUserPreferredUILanguages(flags, &mut count, names, &mut length) }?;
    let first = buffer.split(|unit| *unit == 0).next().unwrap_or_default();
    Ok(String::from_utf16_lossy(first))
}
