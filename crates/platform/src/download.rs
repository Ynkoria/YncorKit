use crate::Result;
use std::ffi::c_void;
use windows::Win32::Networking::WinInet::{
    INTERNET_FLAG_NO_CACHE_WRITE, INTERNET_FLAG_NO_COOKIES, INTERNET_FLAG_NO_UI,
    INTERNET_FLAG_RELOAD, INTERNET_FLAG_SECURE, INTERNET_OPEN_TYPE_PRECONFIG,
    INTERNET_OPTION_CONNECT_TIMEOUT, INTERNET_OPTION_RECEIVE_TIMEOUT, InternetCloseHandle,
    InternetOpenUrlW, InternetOpenW, InternetReadFile, InternetSetOptionW,
};
use windows::core::{Error, HSTRING, PCWSTR, w};

static TIMEOUT: u32 = 8_000;
const MAX_SIZE: usize = 256 * 1024;

struct Connection(*mut c_void);

impl Connection {
    fn new(handle: *mut c_void) -> Result<Self> {
        if handle.is_null() { Err(Error::from_thread()) } else { Ok(Self(handle)) }
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        let _ = unsafe { InternetCloseHandle(self.0) };
    }
}

pub fn download(address: &str) -> Result<Vec<u8>> {
    let flags = INTERNET_FLAG_SECURE
        | INTERNET_FLAG_RELOAD
        | INTERNET_FLAG_NO_CACHE_WRITE
        | INTERNET_FLAG_NO_COOKIES
        | INTERNET_FLAG_NO_UI;
    unsafe {
        let access = INTERNET_OPEN_TYPE_PRECONFIG.0;
        let session = InternetOpenW(w!("YncorKit"), access, PCWSTR::null(), PCWSTR::null(), 0);
        let session = Connection::new(session)?;
        for option in [INTERNET_OPTION_CONNECT_TIMEOUT, INTERNET_OPTION_RECEIVE_TIMEOUT] {
            let value = (&raw const TIMEOUT).cast();
            InternetSetOptionW(Some(session.0), option, Some(value), size_of::<u32>() as u32)?;
        }
        let page = InternetOpenUrlW(session.0, &HSTRING::from(address), None, flags, None);
        let page = Connection::new(page)?;
        let mut content = Vec::new();
        let mut part = [0u8; 8192];
        while content.len() < MAX_SIZE {
            let mut read = 0;
            InternetReadFile(page.0, part.as_mut_ptr().cast(), part.len() as u32, &mut read)?;
            if read == 0 {
                break;
            }
            content.extend_from_slice(&part[..read as usize]);
        }
        Ok(content)
    }
}
