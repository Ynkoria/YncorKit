use crate::Result;
use crate::screen::Capture;
use std::time::Duration;
use std::{ptr, thread};
use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND};
use windows::Win32::Graphics::Gdi::{BITMAPINFOHEADER, BI_RGB};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard,
    RegisterClipboardFormatW, SetClipboardData,
};
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::System::Ole::{CF_DIB, CF_UNICODETEXT};
use windows::core::{Error, PCWSTR, w};

const TRIES: usize = 5;
const PAUSE: Duration = Duration::from_millis(30);
const SECRET: [PCWSTR; 2] =
    [w!("ExcludeClipboardContentFromMonitorProcessing"), w!("Clipboard Viewer Ignore")];
const ALLOWED: PCWSTR = w!("CanIncludeInClipboardHistory");

pub fn read_text() -> Option<String> {
    let open = |_| {
        let is_open = unsafe { OpenClipboard(None) }.is_ok();
        if !is_open {
            thread::sleep(PAUSE);
        }
        is_open
    };
    if !(0..TRIES).any(open) {
        return None;
    }
    let text = if is_secret() { None } else { get(u32::from(CF_UNICODETEXT.0)) };
    let _ = unsafe { CloseClipboard() };
    let units: Vec<_> = text?
        .chunks_exact(2)
        .map(|unit| u16::from_le_bytes([unit[0], unit[1]]))
        .take_while(|unit| *unit != 0)
        .collect();
    Some(String::from_utf16_lossy(&units))
}

fn is_secret() -> bool {
    let is_there = |format| unsafe { IsClipboardFormatAvailable(format) }.is_ok();
    let is_marked = SECRET.iter().any(|name| is_there(unsafe { RegisterClipboardFormatW(*name) }));
    let allowed = unsafe { RegisterClipboardFormatW(ALLOWED) };
    is_marked
        || (is_there(allowed)
            && get(allowed).is_none_or(|value| value.iter().take(4).all(|part| *part == 0)))
}

fn get(format: u32) -> Option<Vec<u8>> {
    unsafe {
        let memory = HGLOBAL(GetClipboardData(format).ok()?.0);
        let content = GlobalLock(memory);
        if content.is_null() {
            return None;
        }
        let bytes = std::slice::from_raw_parts(content.cast::<u8>(), GlobalSize(memory)).to_vec();
        let _ = GlobalUnlock(memory);
        Some(bytes)
    }
}

pub fn copy_image(window: isize, capture: &Capture, png: &[u8]) -> Result<()> {
    let bitmap = bitmap(capture);
    unsafe {
        OpenClipboard(Some(HWND(window as _)))?;
        let result = EmptyClipboard()
            .and_then(|()| put(u32::from(CF_DIB.0), &bitmap))
            .and_then(|()| put(RegisterClipboardFormatW(w!("PNG")), png));
        let _ = CloseClipboard();
        result
    }
}

fn put(format: u32, content: &[u8]) -> Result<()> {
    unsafe {
        let memory = GlobalAlloc(GMEM_MOVEABLE, content.len())?;
        let target = GlobalLock(memory);
        if target.is_null() {
            let error = Error::from_thread();
            let _ = GlobalFree(Some(memory));
            return Err(error);
        }
        ptr::copy_nonoverlapping(content.as_ptr(), target.cast(), content.len());
        let _ = GlobalUnlock(memory);
        if let Err(error) = SetClipboardData(format, Some(HANDLE(memory.0))) {
            let _ = GlobalFree(Some(memory));
            return Err(error);
        }
    }
    Ok(())
}

fn bitmap(capture: &Capture) -> Vec<u8> {
    let header = BITMAPINFOHEADER {
        biSize: size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: capture.width as i32,
        biHeight: capture.height as i32,
        biPlanes: 1,
        biBitCount: 32,
        biCompression: BI_RGB.0,
        biSizeImage: capture.pixels.len() as u32,
        ..Default::default()
    };
    let header: [u8; size_of::<BITMAPINFOHEADER>()] = unsafe { std::mem::transmute(header) };
    let rows = capture.pixels.chunks_exact(capture.width as usize * 4).rev();
    header.into_iter().chain(rows.flatten().copied()).collect()
}
