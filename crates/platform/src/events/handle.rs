use windows::Win32::System::EventLog::{EVT_HANDLE, EvtClose};

pub(super) struct Handle(pub EVT_HANDLE);

impl Handle {
    pub fn raw(value: isize) -> Self {
        Self(EVT_HANDLE(value))
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        let _ = unsafe { EvtClose(self.0) };
    }
}
