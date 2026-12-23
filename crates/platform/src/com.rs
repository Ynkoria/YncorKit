use windows::Win32::System::Com::{COINIT, CoInitializeEx, CoUninitialize};

pub struct ComSession {
    owned: bool,
}

impl ComSession {
    pub fn open(mode: COINIT) -> Self {
        let owned = unsafe { CoInitializeEx(None, mode) }.is_ok();
        Self { owned }
    }
}

impl Drop for ComSession {
    fn drop(&mut self) {
        if self.owned {
            unsafe { CoUninitialize() };
        }
    }
}
