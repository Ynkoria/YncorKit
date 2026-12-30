use crate::Result;
use windows::Win32::Media::MediaFoundation::{
    IMFAttributes, MF_VERSION, MFCreateAttributes, MFSTARTUP_FULL, MFShutdown, MFStartup,
};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::System::LibraryLoader::{LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
use windows::core::{Error, PCWSTR, w};

const LIBRARIES: [PCWSTR; 3] = [w!("mf.dll"), w!("mfplat.dll"), w!("mfreadwrite.dll")];

pub struct MediaSession {
    owns_com: bool,
}

impl MediaSession {
    pub fn open() -> Result<Self> {
        for library in LIBRARIES {
            unsafe { LoadLibraryExW(library, None, LOAD_LIBRARY_SEARCH_SYSTEM32) }?;
        }
        let owns_com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
        let session = Self { owns_com };
        unsafe { MFStartup(MF_VERSION, MFSTARTUP_FULL) }?;
        Ok(session)
    }
}

impl Drop for MediaSession {
    fn drop(&mut self) {
        unsafe {
            let _ = MFShutdown();
            if self.owns_com {
                CoUninitialize();
            }
        }
    }
}

pub fn attributes() -> Result<IMFAttributes> {
    let mut attributes = None;
    unsafe { MFCreateAttributes(&mut attributes, 6) }?;
    attributes.ok_or_else(Error::empty)
}
