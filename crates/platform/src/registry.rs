use windows::Win32::Foundation::{ERROR_MORE_DATA, ERROR_SUCCESS};
use windows::Win32::System::Registry::{
    HKEY, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY, REG_EXPAND_SZ, REG_SZ, REG_VALUE_TYPE,
    RRF_RT_REG_DWORD, RegCloseKey, RegEnumKeyExW, RegEnumValueW, RegGetValueW, RegOpenKeyExW,
};
use windows::core::{HSTRING, PWSTR};

const MAX_NAME: usize = 16_384;
const MAX_KEY_NAME: usize = 256;
const FIRST_LENGTH: usize = 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Wide,
    Narrow,
}

pub struct Value {
    pub name: String,
    kind: REG_VALUE_TYPE,
    pub data: Vec<u8>,
}

impl Value {
    pub fn text(&self) -> Option<String> {
        if self.kind != REG_SZ && self.kind != REG_EXPAND_SZ {
            return None;
        }
        let units: Vec<_> = self
            .data
            .chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
            .take_while(|unit| *unit != 0)
            .collect();
        Some(String::from_utf16_lossy(&units))
    }
}

struct Key(HKEY);

impl Key {
    fn open(key: HKEY, folder: &str, view: View) -> Option<Self> {
        let view = match view {
            View::Wide => KEY_WOW64_64KEY,
            View::Narrow => KEY_WOW64_32KEY,
        };
        let mut opened = HKEY::default();
        let folder = HSTRING::from(folder);
        let result = unsafe { RegOpenKeyExW(key, &folder, None, KEY_READ | view, &mut opened) };
        (result == ERROR_SUCCESS).then_some(Self(opened))
    }

    fn value(&self, index: u32) -> Option<Value> {
        let mut name = vec![0_u16; MAX_NAME];
        let mut data = vec![0_u8; FIRST_LENGTH];
        loop {
            let (mut name_length, mut length) = (name.len() as u32, data.len() as u32);
            let mut kind = 0;
            let result = unsafe {
                RegEnumValueW(
                    self.0,
                    index,
                    Some(PWSTR(name.as_mut_ptr())),
                    &mut name_length,
                    None,
                    Some(&mut kind),
                    Some(data.as_mut_ptr()),
                    Some(&mut length),
                )
            };
            if result == ERROR_MORE_DATA && length as usize > data.len() {
                data.resize(length as usize, 0);
                continue;
            }
            if result != ERROR_SUCCESS {
                return None;
            }
            data.truncate(length as usize);
            return Some(Value {
                name: String::from_utf16_lossy(&name[..name_length as usize]),
                kind: REG_VALUE_TYPE(kind),
                data,
            });
        }
    }

    fn folder(&self, index: u32) -> Option<String> {
        let mut name = [0_u16; MAX_KEY_NAME];
        let mut length = name.len() as u32;
        let target = Some(PWSTR(name.as_mut_ptr()));
        let result =
            unsafe { RegEnumKeyExW(self.0, index, target, &mut length, None, None, None, None) };
        (result == ERROR_SUCCESS).then(|| String::from_utf16_lossy(&name[..length as usize]))
    }
}

impl Drop for Key {
    fn drop(&mut self) {
        let _ = unsafe { RegCloseKey(self.0) };
    }
}

pub fn values(key: HKEY, folder: &str, view: View) -> Vec<Value> {
    let key = Key::open(key, folder, view);
    key.iter().flat_map(|key| (0..).map_while(|index| key.value(index))).collect()
}

pub fn folders(key: HKEY, folder: &str) -> Vec<String> {
    let key = Key::open(key, folder, View::Wide);
    key.iter().flat_map(|key| (0..).map_while(|index| key.folder(index))).collect()
}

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
