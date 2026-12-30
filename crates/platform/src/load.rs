use crate::Result;
use std::time::Duration;
use windows::Win32::Foundation::{ERROR_SUCCESS, FILETIME, HLOCAL, LocalFree};
use windows::Win32::System::Power::{
    GetSystemPowerStatus, PowerGetActiveScheme, SYSTEM_POWER_STATUS,
};
use windows::Win32::System::SystemInformation::{
    GetTickCount64, GlobalMemoryStatusEx, MEMORYSTATUSEX,
};
use windows::Win32::System::SystemServices::GUID_MAX_POWER_SAVINGS;
use windows::Win32::System::Threading::GetSystemTimes;

const NO_BATTERY: u8 = 128;
const UNKNOWN: u8 = 255;

#[derive(Clone, Copy, Debug)]
pub struct ProcessorTimes {
    idle: u64,
    total: u64,
}

impl ProcessorTimes {
    pub fn read() -> Result<Self> {
        let [mut idle, mut kernel, mut user] = [FILETIME::default(); 3];
        unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)) }?;
        let number = |time: FILETIME| {
            (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime)
        };
        Ok(Self {
            idle: number(idle),
            total: number(kernel) + number(user),
        })
    }

    pub fn use_since(self, earlier: Self) -> Option<f32> {
        let total = self.total.checked_sub(earlier.total).filter(|total| *total > 0)?;
        let idle = self.idle.saturating_sub(earlier.idle).min(total);
        Some((total - idle) as f32 / total as f32)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Memory {
    pub used: u64,
    pub total: u64,
}

pub fn memory() -> Result<Memory> {
    let mut status = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..MEMORYSTATUSEX::default()
    };
    unsafe { GlobalMemoryStatusEx(&mut status) }?;
    Ok(Memory {
        used: status.ullTotalPhys - status.ullAvailPhys,
        total: status.ullTotalPhys,
    })
}

#[derive(Clone, Copy, Debug)]
pub struct Battery {
    pub percent: u8,
    pub plugged_in: bool,
}

pub fn battery() -> Option<Battery> {
    let mut status = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut status) }.ok()?;
    let is_missing = status.BatteryFlag & NO_BATTERY != 0 || status.BatteryLifePercent == UNKNOWN;
    (!is_missing).then_some(Battery {
        percent: status.BatteryLifePercent,
        plugged_in: status.ACLineStatus == 1,
    })
}

pub fn saves_power() -> Option<bool> {
    let mut status = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut status) }.ok()?;
    let mut plan = std::ptr::null_mut();
    let result = unsafe { PowerGetActiveScheme(None, &mut plan) };
    if result != ERROR_SUCCESS || plan.is_null() {
        return Some(status.SystemStatusFlag == 1).filter(|saving| *saving);
    }
    let saving_plan = unsafe { *plan } == GUID_MAX_POWER_SAVINGS;
    unsafe { LocalFree(Some(HLOCAL(plan.cast()))) };
    Some(saving_plan || status.SystemStatusFlag == 1)
}

pub fn time_since_start() -> Duration {
    Duration::from_millis(unsafe { GetTickCount64() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn processor_use_comes_from_the_difference() {
        let earlier = ProcessorTimes { idle: 100, total: 200 };
        let later = ProcessorTimes { idle: 175, total: 300 };
        assert_eq!(later.use_since(earlier), Some(0.25));
        assert_eq!(earlier.use_since(earlier), None);
        assert_eq!(earlier.use_since(later), None);
    }

    #[test]
    fn memory_in_use_is_less_than_all_memory() {
        assert!(memory().is_ok_and(|memory| memory.used > 0 && memory.used < memory.total));
    }
}
