use crate::Result;
use crate::com::ComSession;
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC,
    DeleteObject, GetDIBits, GetObjectW, HBITMAP,
};
use windows::Win32::System::Com::COINIT_APARTMENTTHREADED;
use windows::Win32::UI::Shell::{
    IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_ICONONLY,
};
use windows::core::{Error, HSTRING};

#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

pub fn icon_of(target: &str, side: u32) -> Option<Picture> {
    let _com = ComSession::open(COINIT_APARTMENTTHREADED);
    let picture = unsafe {
        let item: IShellItemImageFactory =
            SHCreateItemFromParsingName(&HSTRING::from(target), None).ok()?;
        let size = SIZE { cx: side as i32, cy: side as i32 };
        let bitmap = item.GetImage(size, SIIGBF_ICONONLY).ok()?;
        let picture = read(bitmap);
        let _ = DeleteObject(bitmap.into());
        picture.ok()?
    };
    Some(repaired(picture))
}

unsafe fn read(bitmap: HBITMAP) -> Result<Picture> {
    let mut details = BITMAP::default();
    unsafe {
        let size = size_of::<BITMAP>() as i32;
        if GetObjectW(bitmap.into(), size, Some((&raw mut details).cast())) == 0 {
            return Err(Error::from_thread());
        }
        let (width, height) = (details.bmWidth, details.bmHeight.abs());
        let mut wanted = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut pixels = vec![0_u8; (width * height * 4) as usize];
        let sheet = CreateCompatibleDC(None);
        let target = Some(pixels.as_mut_ptr().cast());
        let lines = GetDIBits(sheet, bitmap, 0, height as u32, target, &mut wanted, DIB_RGB_COLORS);
        let _ = DeleteDC(sheet);
        if lines == 0 {
            return Err(Error::from_thread());
        }
        Ok(Picture { width: width as u32, height: height as u32, pixels })
    }
}

fn repaired(mut picture: Picture) -> Picture {
    let has_no_alpha = picture.pixels.iter().skip(3).step_by(4).all(|alpha| *alpha == 0);
    for pixel in picture.pixels.chunks_exact_mut(4) {
        if has_no_alpha {
            pixel[3] = u8::MAX;
            continue;
        }
        let alpha = u32::from(pixel[3]);
        if (1..255).contains(&alpha) {
            for channel in &mut pixel[..3] {
                *channel = (u32::from(*channel) * 255 / alpha).min(255) as u8;
            }
        }
    }
    picture
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clear_edges_keep_their_color() {
        let picture = Picture { width: 2, height: 1, pixels: vec![64, 0, 0, 128, 9, 9, 9, 255] };
        assert_eq!(repaired(picture).pixels, [127, 0, 0, 128, 9, 9, 9, 255]);
        let solid = Picture { width: 1, height: 1, pixels: vec![5, 6, 7, 0] };
        assert_eq!(repaired(solid).pixels, [5, 6, 7, 255]);
    }

    #[test]
    fn a_program_has_an_icon() {
        let program = crate::shell::system_folder().join("notepad.exe");
        let picture = icon_of(&program.to_string_lossy(), 48);
        assert!(picture.is_some_and(|picture| picture.width >= 32 && picture.pixels.iter().any(|part| *part > 0)));
        assert_eq!(icon_of("C:\\nowhere\\nothing.exe", 48), None);
    }
}
