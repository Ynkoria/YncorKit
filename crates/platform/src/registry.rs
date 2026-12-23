use windows::Win32::System::Registry::{HKEY, REG_VALUE_TYPE, RRF_RT_REG_DWORD, RegGetValueW};
use windows::core::HSTRING;

pub fn number(key: HKEY, folder: &str, name: &str) -> Option<u32> {
    let (mut value, mut length) = (0_u32, size_of::<u32>() as u32);
    let mut kind = REG_VALUE_TYPE::default();
    unsafe {
        RegGetValueW(
            key,
            &HSTRING::from(folder),
            &HSTRING::from(name),
            RRF_RT_REG_DWORD,
            Some(&mut kind),
            Some((&raw mut value).cast()),
            Some(&mut length),
        )
    }
    .is_ok()
    .then_some(value)
}
