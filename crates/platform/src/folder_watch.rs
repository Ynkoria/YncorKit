use crate::Result;
use std::path::Path;
use std::time::Duration;
use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0};
use windows::Win32::Storage::FileSystem::{
    FILE_NOTIFY_CHANGE_FILE_NAME, FindCloseChangeNotification, FindFirstChangeNotificationW,
    FindNextChangeNotification,
};
use windows::Win32::System::Threading::WaitForSingleObject;
use windows::core::HSTRING;

pub struct FolderWatch(HANDLE);

impl FolderWatch {
    pub fn start(folder: &Path) -> Result<Self> {
        let folder = HSTRING::from(folder);
        unsafe { FindFirstChangeNotificationW(&folder, false, FILE_NOTIFY_CHANGE_FILE_NAME) }
            .map(Self)
    }

    pub fn wait(&self, limit: Duration) -> bool {
        let limit = limit.as_millis() as u32;
        let changed = unsafe { WaitForSingleObject(self.0, limit) } == WAIT_OBJECT_0;
        changed && unsafe { FindNextChangeNotification(self.0) }.is_ok()
    }
}

impl Drop for FolderWatch {
    fn drop(&mut self) {
        let _ = unsafe { FindCloseChangeNotification(self.0) };
    }
}
