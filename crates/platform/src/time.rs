use std::time::{Duration, SystemTime, UNIX_EPOCH};
use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Time::{
    FileTimeToSystemTime, SystemTimeToFileTime, SystemTimeToTzSpecificLocalTime,
};

const UNIX_EPOCH_TICKS: u64 = 116_444_736_000_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalTime {
    pub year: u16,
    pub month: u16,
    pub day: u16,
    pub hour: u16,
    pub minute: u16,
    pub second: u16,
}

impl LocalTime {
    pub fn date(&self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

pub fn from_filetime(value: u64) -> SystemTime {
    let elapsed = value.saturating_sub(UNIX_EPOCH_TICKS);
    UNIX_EPOCH + Duration::from_nanos(elapsed.saturating_mul(100))
}

pub(crate) fn from_systemtime(time: &SYSTEMTIME) -> Option<SystemTime> {
    let mut file = FILETIME::default();
    unsafe { SystemTimeToFileTime(time, &mut file) }.ok()?;
    let value = (u64::from(file.dwHighDateTime) << 32) | u64::from(file.dwLowDateTime);
    Some(from_filetime(value))
}

pub fn local(time: SystemTime) -> Option<LocalTime> {
    let elapsed = time.duration_since(UNIX_EPOCH).ok()?.as_nanos() / 100;
    let value = u64::try_from(elapsed).ok()? + UNIX_EPOCH_TICKS;
    let file = FILETIME {
        dwLowDateTime: value as u32,
        dwHighDateTime: (value >> 32) as u32,
    };
    let (mut universal, mut local) = (SYSTEMTIME::default(), SYSTEMTIME::default());
    unsafe {
        FileTimeToSystemTime(&file, &mut universal).ok()?;
        SystemTimeToTzSpecificLocalTime(None, &universal, &mut local).ok()?;
    }
    Some(convert(&local))
}

pub fn now() -> LocalTime {
    convert(&unsafe { GetLocalTime() })
}

fn convert(time: &SYSTEMTIME) -> LocalTime {
    LocalTime {
        year: time.wYear,
        month: time.wMonth,
        day: time.wDay,
        hour: time.wHour,
        minute: time.wMinute,
        second: time.wSecond,
    }
}
