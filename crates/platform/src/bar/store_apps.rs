use super::App;
use super::apps::{APPS, name_of};
use crate::process::Handle;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, PoisonError};
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::Storage::Packaging::Appx::GetApplicationUserModelId;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
use windows::core::PWSTR;

const LONGEST: u32 = 256;

static KNOWN: LazyLock<Mutex<HashMap<String, Option<String>>>> = LazyLock::new(Mutex::default);

pub fn store_app(process: u32) -> Option<App> {
    let target = format!("{APPS}{}", id_of(process)?);
    app_named(&target)
}

pub fn app_named(target: &str) -> Option<App> {
    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    let name = known.entry(target.to_owned()).or_insert_with(|| name_of(target)).clone()?;
    Some(App { name, target: target.to_owned() })
}

fn id_of(process: u32) -> Option<String> {
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process) }.map(Handle).ok()?;
    let (mut length, mut id) = (LONGEST, [0; LONGEST as usize]);
    let is_read = unsafe { GetApplicationUserModelId(process.0, &mut length, Some(PWSTR(id.as_mut_ptr()))) };
    let length = (length as usize).checked_sub(1).filter(|length| is_read == ERROR_SUCCESS && *length > 0)?;
    Some(String::from_utf16_lossy(&id[..length]))
}
