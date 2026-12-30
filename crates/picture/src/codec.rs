use crate::RgbaImage;
use std::path::Path;
use windows::Win32::Foundation::GENERIC_READ;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::StructuredStorage::{CreateStreamOnHGlobal, IPropertyBag2, PROPBAG2};
use windows::Win32::System::Com::*;
use windows::core::{GUID, HSTRING, Result};

const MOST_PIXELS: u64 = 128 * 1024 * 1024;
const STRIP: u32 = 64;

struct Com(bool);

impl Com {
    fn open() -> Self {
        Self(unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok())
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() };
        }
    }
}

fn factory() -> Result<IWICImagingFactory> {
    unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }
}

fn converted(
    factory: &IWICImagingFactory,
    decoder: &IWICBitmapDecoder,
    format: &GUID,
) -> Result<(IWICFormatConverter, u32, u32)> {
    let (mut width, mut height) = (0, 0);
    unsafe {
        let frame = decoder.GetFrame(0)?;
        let converter = factory.CreateFormatConverter()?;
        converter.Initialize(&frame, format, WICBitmapDitherTypeNone, None, 0., WICBitmapPaletteTypeCustom)?;
        converter.GetSize(&mut width, &mut height)?;
        Ok((converter, width, height))
    }
}

pub fn decode(bytes: &[u8]) -> Option<RgbaImage> {
    let _com = Com::open();
    read(bytes).ok().flatten()
}

fn read(bytes: &[u8]) -> Result<Option<RgbaImage>> {
    let factory = factory()?;
    let (converter, width, height) = unsafe {
        let stream = factory.CreateStream()?;
        stream.InitializeFromMemory(bytes)?;
        let decoder = factory.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?;
        converted(&factory, &decoder, &GUID_WICPixelFormat32bppRGBA)?
    };
    if u64::from(width) * u64::from(height) > MOST_PIXELS {
        return Ok(None);
    }
    let mut pixels = vec![0; width as usize * height as usize * 4];
    unsafe { converter.CopyPixels(std::ptr::null(), width * 4, &mut pixels)? };
    Ok(RgbaImage::from_raw(width, height, pixels))
}

pub struct Rows {
    source: IWICFormatConverter,
    pub width: u32,
    pub height: u32,
    _com: Com,
}

impl Rows {
    pub fn open(path: &Path) -> Result<Self> {
        let com = Com::open();
        let factory = factory()?;
        let path = HSTRING::from(path);
        let decoder = unsafe {
            factory.CreateDecoderFromFilename(&path, None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)?
        };
        let (source, width, height) = converted(&factory, &decoder, &GUID_WICPixelFormat24bppBGR)?;
        Ok(Self { source, width, height, _com: com })
    }

    pub fn each(&self, mut found: impl FnMut(&[u8])) -> Result<()> {
        let line = self.width * 3;
        let mut strip = vec![0; line as usize * STRIP as usize];
        for top in (0..self.height).step_by(STRIP as usize) {
            let count = STRIP.min(self.height - top);
            let part = WICRect { X: 0, Y: top as i32, Width: self.width as i32, Height: count as i32 };
            let rows = &mut strip[..line as usize * count as usize];
            unsafe { self.source.CopyPixels(&part, line, rows)? };
            rows.chunks_exact(line as usize).for_each(&mut found);
        }
        Ok(())
    }
}

pub fn encode(width: u32, height: u32, colors: &[u8]) -> Result<Vec<u8>> {
    let _com = Com::open();
    let factory = factory()?;
    unsafe {
        let stream = CreateStreamOnHGlobal(Default::default(), true)?;
        let encoder = factory.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null())?;
        encoder.Initialize(&stream, WICBitmapEncoderNoCache)?;
        let mut frame = None;
        let mut bag: Option<IPropertyBag2> = None;
        encoder.CreateNewFrame(&mut frame, &mut bag)?;
        let frame = frame.ok_or_else(windows::core::Error::empty)?;
        if let Some(bag) = &bag {
            let mut name: Vec<u16> = "FilterOption\0".encode_utf16().collect();
            let option = PROPBAG2 { pstrName: windows::core::PWSTR(name.as_mut_ptr()), ..Default::default() };
            bag.Write(1, &option, &windows::Win32::System::Variant::VARIANT::from(WICPngFilterSub.0 as u8))?;
        }
        frame.Initialize(bag.as_ref())?;
        frame.SetSize(width, height)?;
        frame.SetPixelFormat(&mut GUID_WICPixelFormat24bppBGR.clone())?;
        frame.WritePixels(height, width * 3, colors)?;
        frame.Commit()?;
        encoder.Commit()?;
        let mut stat = STATSTG::default();
        stream.Stat(&mut stat, STATFLAG_NONAME)?;
        stream.Seek(0, STREAM_SEEK_SET, None)?;
        let mut bytes = vec![0; stat.cbSize as usize];
        let mut count = 0;
        stream.Read(bytes.as_mut_ptr().cast(), bytes.len() as u32, Some(&mut count)).ok()?;
        bytes.truncate(count as usize);
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_written_picture_is_read_again() {
        let (width, height) = (37, 131);
        let colors: Vec<u8> = (0..width * height * 3).map(|place| (place * 7 % 251) as u8).collect();
        let png = encode(width, height, &colors).unwrap_or_default();
        let picture = decode(&png);
        assert_eq!(picture.as_ref().map(RgbaImage::dimensions), Some((width, height)));
        let shown = picture.iter().flat_map(|picture| picture.pixels()).flat_map(|[red, green, blue, _]| [blue, green, red]);
        assert!(shown.eq(colors.iter().copied()));

        let path = std::env::temp_dir().join(format!("yncorkit-rows-{}.png", std::process::id()));
        assert!(std::fs::write(&path, &png).is_ok());
        let mut read = Vec::new();
        let is_read = Rows::open(&path).and_then(|rows| rows.each(|row| read.extend_from_slice(row)));
        let _ = std::fs::remove_file(&path);
        assert!(is_read.is_ok() && read == colors);
    }

    #[test]
    fn broken_pictures_are_refused() {
        assert!(decode(b"").is_none() && decode(b"\x89PNG\r\n\x1a\n").is_none());
        assert!(Rows::open(Path::new("no such picture.png")).is_err());
    }
}
