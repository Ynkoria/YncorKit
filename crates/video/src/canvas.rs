use crate::device::Device;
use crate::look::shrunk;
use crate::painter::{Layer, Painter, RGB, VIDEO};
use crate::reader::{Picture, Reader, Shot};
use crate::writer::texture_of;
use crate::Result;
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct3D11::{
    D3D11_BIND_RENDER_TARGET, D3D11_CPU_ACCESS_READ, D3D11_MAP_READ, D3D11_MAPPED_SUBRESOURCE,
    D3D11_TEXTURE2D_DESC, D3D11_USAGE_DEFAULT, D3D11_USAGE_STAGING, ID3D11Texture2D,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::core::Error;

type Size = (u32, u32);

pub struct Canvas {
    device: Device,
    size: Size,
    sheets: Option<[ID3D11Texture2D; 2]>,
}

pub struct Shrinker {
    painter: Painter,
    from: RECT,
    pub size: Size,
}

impl Canvas {
    pub fn new(device: Device) -> Self {
        Self { device, size: (0, 0), sheets: None }
    }

    pub fn drawn(&mut self, size: Size) -> Result<ID3D11Texture2D> {
        self.sheets(size).map(|[drawn, _]| drawn)
    }

    pub fn copy(&mut self, drawn: &ID3D11Texture2D, (width, height): Size) -> Result<Picture> {
        let [_, read] = self.sheets((width, height))?;
        let context = &self.device.context;
        let row = width as usize * 4;
        let mut pixels = Vec::with_capacity(row * height as usize);
        let mut view = D3D11_MAPPED_SUBRESOURCE::default();
        unsafe {
            context.CopyResource(&read, drawn);
            context.Map(&read, 0, D3D11_MAP_READ, 0, Some(&mut view))?;
            for number in 0..height as usize {
                let line = view.pData.cast::<u8>().add(number * view.RowPitch as usize);
                pixels.extend_from_slice(std::slice::from_raw_parts(line, row));
            }
            context.Unmap(&read, 0);
        }
        pixels.iter_mut().skip(3).step_by(4).for_each(|alpha| *alpha = 255);
        Ok(Picture { width, height, pixels })
    }

    fn sheets(&mut self, size: Size) -> Result<[ID3D11Texture2D; 2]> {
        if let Some(sheets) = self.sheets.as_ref().filter(|_| self.size == size) {
            return Ok(sheets.clone());
        }
        let sheets = [sheet(&self.device, size, false)?, sheet(&self.device, size, true)?];
        self.sheets = Some(sheets.clone());
        self.size = size;
        Ok(sheets)
    }
}

impl Shrinker {
    pub fn new(reader: &Reader, device: &Device, room: Size) -> Result<Self> {
        let details = reader.details()?;
        let size = shrunk((details.width, details.height), room);
        let from = whole((details.width, details.height));
        Ok(Self { painter: Painter::new(device, size, RGB)?, from, size })
    }

    pub fn paint(&self, shot: &Shot, sheet: &ID3D11Texture2D) -> Result<()> {
        let (texture, slice) = texture_of(&shot.sample)?;
        let layer = Layer {
            texture: &texture,
            slice,
            colors: VIDEO,
            from: self.from,
            to: whole(self.size),
            turn: 0,
            is_clear: false,
            strength: 1.,
        };
        self.painter.paint((sheet, 0), &[layer])
    }
}

pub fn whole((width, height): Size) -> RECT {
    RECT { left: 0, top: 0, right: width as i32, bottom: height as i32 }
}

pub fn sheet(device: &Device, (width, height): Size, is_read: bool) -> Result<ID3D11Texture2D> {
    let (usage, uses, access) = if is_read {
        (D3D11_USAGE_STAGING, 0, D3D11_CPU_ACCESS_READ.0 as u32)
    } else {
        (D3D11_USAGE_DEFAULT, D3D11_BIND_RENDER_TARGET.0 as u32, 0)
    };
    let details = D3D11_TEXTURE2D_DESC {
        Width: width,
        Height: height,
        MipLevels: 1,
        ArraySize: 1,
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Usage: usage,
        BindFlags: uses,
        CPUAccessFlags: access,
        MiscFlags: 0,
    };
    let mut texture = None;
    unsafe { device.device.CreateTexture2D(&details, None, Some(&mut texture)) }?;
    texture.ok_or_else(Error::empty)
}
