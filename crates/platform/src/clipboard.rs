use crate::Result;
use crate::screen::Capture;
use std::ptr;
use windows::Win32::Foundation::{GlobalFree, HANDLE, HWND};
use windows::Win32::Graphics::Gdi::{BITMAPINFOHEADER, BI_RGB};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
};
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
use windows::Win32::System::Ole::CF_DIB;
use windows::core::{Error, w};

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
