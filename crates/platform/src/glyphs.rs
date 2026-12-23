use crate::screen::Capture;
use std::ffi::c_void;
use windows::Win32::Foundation::{COLORREF, RECT};
use windows::Win32::Graphics::Gdi::{
    ANTIALIASED_QUALITY, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC,
    CreateDIBSection, CreateFontW, DEFAULT_CHARSET, DIB_RGB_COLORS, DT_NOCLIP, DT_NOPREFIX,
    DeleteDC, DeleteObject, DrawTextW, GdiFlush, GetTextFaceW, HBITMAP, HDC, HFONT, HGDIOBJ,
    SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
};
use windows::core::HSTRING;

pub struct Pen {
    context: HDC,
    bitmap: HBITMAP,
    font: HFONT,
    previous: [HGDIOBJ; 2],
    bits: *mut u8,
    side: i32,
}

impl Pen {
    pub fn new(font: &str, height: i32, bold: bool) -> Option<Self> {
        let side = height * 5 / 2;
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: side,
                biHeight: -side,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut c_void = std::ptr::null_mut();
        let pen = unsafe {
            let context = CreateCompatibleDC(None);
            let created = CreateDIBSection(Some(context), &info, DIB_RGB_COLORS, &mut bits, None, 0);
            let Ok(bitmap) = created else {
                let _ = DeleteDC(context);
                return None;
            };
            let weight = if bold { 700 } else { 400 };
            let name = HSTRING::from(font);
            let handle = CreateFontW(
                -height, 0, 0, 0, weight, 0, 0, 0, DEFAULT_CHARSET, Default::default(),
                Default::default(), ANTIALIASED_QUALITY, 0, &name,
            );
            let previous = [
                SelectObject(context, bitmap.into()),
                SelectObject(context, handle.into()),
            ];
            SetBkMode(context, TRANSPARENT);
            SetTextColor(context, COLORREF(0x00ff_ffff));
            Self { context, bitmap, font: handle, previous, bits: bits.cast(), side }
        };
        (pen.face() == font).then_some(pen)
    }

    pub fn draw(&self, letter: char) -> Capture {
        let length = (self.side * self.side * 4) as usize;
        let mut text = [0; 2];
        let text = letter.encode_utf16(&mut text);
        let start = self.side / 4;
        let mut area = RECT { left: start, top: start, right: self.side, bottom: self.side };
        let pixels = unsafe {
            self.bits.write_bytes(0, length);
            DrawTextW(self.context, text, &mut area, DT_NOCLIP | DT_NOPREFIX);
            let _ = GdiFlush();
            std::slice::from_raw_parts(self.bits, length).to_vec()
        };
        Capture { width: self.side as u32, height: self.side as u32, pixels }
    }

    fn face(&self) -> String {
        let mut name = [0; 64];
        let length = unsafe { GetTextFaceW(self.context, Some(&mut name)) };
        String::from_utf16_lossy(&name[..(length as usize).saturating_sub(1).min(64)])
    }
}

impl Drop for Pen {
    fn drop(&mut self) {
        unsafe {
            for object in self.previous {
                SelectObject(self.context, object);
            }
            let _ = DeleteObject(self.font.into());
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.context);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Pen;

    #[test]
    fn letters_are_drawn_with_the_wanted_font() {
        let pen = Pen::new("Arial", 20, false);
        let has_ink = pen.map(|pen| pen.draw('8').pixels.iter().any(|value| *value > 200));
        assert_eq!(has_ink, Some(true));
        assert!(Pen::new("No Such Font", 20, false).is_none());
    }
}
