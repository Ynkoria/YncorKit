use crate::Result;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows::Win32::System::IO::DeviceIoControl;
use windows::Win32::System::Ioctl::{
    DEVICE_SEEK_PENALTY_DESCRIPTOR, DISK_PERFORMANCE, IOCTL_DISK_PERFORMANCE,
    IOCTL_STORAGE_QUERY_PROPERTY, PropertyStandardQuery, STORAGE_PROPERTY_QUERY,
    StorageDeviceSeekPenaltyProperty,
};
use windows::core::HSTRING;

pub struct Drive(HANDLE);

#[derive(Clone, Copy, Debug)]
pub struct DriveTimes {
    idle: i64,
    at: i64,
}

impl Drop for Drive {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}

impl Drive {
    pub fn open(name: &str) -> Result<Self> {
        let path = HSTRING::from(format!("\\\\.\\{name}"));
        let shared = FILE_SHARE_READ | FILE_SHARE_WRITE;
        let flags = FILE_FLAGS_AND_ATTRIBUTES(0);
        unsafe { CreateFileW(&path, 0, shared, None, OPEN_EXISTING, flags, None) }.map(Self)
    }

    pub fn times(&self) -> Result<DriveTimes> {
        let mut answer = DISK_PERFORMANCE::default();
        self.ask(IOCTL_DISK_PERFORMANCE, None::<&()>, &mut answer)?;
        Ok(DriveTimes { idle: answer.IdleTime, at: answer.QueryTime })
    }

    pub fn is_spinning(&self) -> Result<bool> {
        let question = STORAGE_PROPERTY_QUERY {
            PropertyId: StorageDeviceSeekPenaltyProperty,
            QueryType: PropertyStandardQuery,
            ..STORAGE_PROPERTY_QUERY::default()
        };
        let mut answer = DEVICE_SEEK_PENALTY_DESCRIPTOR::default();
        self.ask(IOCTL_STORAGE_QUERY_PROPERTY, Some(&question), &mut answer)?;
        Ok(answer.IncursSeekPenalty)
    }

    pub(crate) fn ask<Q, A>(
        &self,
        code: u32,
        question: Option<&Q>,
        answer: &mut A,
    ) -> Result<usize> {
        let mut length = 0;
        unsafe {
            DeviceIoControl(
                self.0,
                code,
                question.map(|question| std::ptr::from_ref(question).cast()),
                question.map_or(0, |question| size_of_val(question) as u32),
                Some(std::ptr::from_mut(answer).cast()),
                size_of::<A>() as u32,
                Some(&mut length),
                None,
            )?;
        }
        Ok(length as usize)
    }
}

impl DriveTimes {
    pub fn busy_since(self, earlier: Self) -> Option<f32> {
        let total = self.at.checked_sub(earlier.at).filter(|total| *total > 0)?;
        let idle = (self.idle - earlier.idle).clamp(0, total);
        Some((total - idle) as f32 / total as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn busy_time_is_what_is_left_of_idle_time() {
        let earlier = DriveTimes { idle: 100, at: 1000 };
        assert_eq!(DriveTimes { idle: 350, at: 2000 }.busy_since(earlier), Some(0.75));
        assert_eq!(DriveTimes { idle: 9000, at: 2000 }.busy_since(earlier), Some(0.));
        assert_eq!(earlier.busy_since(earlier), None);
    }
}
