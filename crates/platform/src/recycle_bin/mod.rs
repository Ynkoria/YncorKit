mod capacity;
mod contents;
mod send;

pub use contents::{BinItem, contents};
pub use send::{Sent, send, send_folder};

use crate::Result;
use windows::Win32::System::Com::COINIT_APARTMENTTHREADED;
use windows::Win32::UI::Shell::{
    SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI, SHERB_NOSOUND, SHEmptyRecycleBinW, SHQUERYRBINFO,
    SHQueryRecycleBinW,
};
use crate::com::ComSession;
use windows::core::{HSTRING, PCWSTR};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BinSize {
    pub items: usize,
    pub bytes: u64,
}

pub fn size(drive: Option<&HSTRING>) -> Result<BinSize> {
    let drive = drive.map_or(PCWSTR::null(), |drive| PCWSTR(drive.as_ptr()));
    let mut information = SHQUERYRBINFO {
        cbSize: size_of::<SHQUERYRBINFO>() as u32,
        ..SHQUERYRBINFO::default()
    };
    unsafe { SHQueryRecycleBinW(drive, &mut information) }?;
    Ok(BinSize {
        items: usize::try_from(information.i64NumItems).unwrap_or_default(),
        bytes: u64::try_from(information.i64Size).unwrap_or_default(),
    })
}

pub fn empty() -> Result<()> {
    let _com = ComSession::open(COINIT_APARTMENTTHREADED);
    let flags = SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND;
    unsafe { SHEmptyRecycleBinW(None, None, flags) }
}
