use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::{
    HKEY, HKEY_LOCAL_MACHINE, KEY_READ, RegCloseKey, RegOpenKeyExW,
};
use windows::core::{PCWSTR, w};

const PENDING_KEYS: [PCWSTR; 2] = [
    w!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Component Based Servicing\RebootPending"),
    w!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\Auto Update\RebootRequired"),
];

pub fn restart_pending() -> bool {
    PENDING_KEYS.into_iter().any(key_exists)
}

fn key_exists(path: PCWSTR) -> bool {
    let mut key = HKEY::default();
    let result = unsafe { RegOpenKeyExW(HKEY_LOCAL_MACHINE, path, None, KEY_READ, &mut key) };
    if result != ERROR_SUCCESS {
        return false;
    }
    let _ = unsafe { RegCloseKey(key) };
    true
}
