use windows::Win32::Graphics::Direct3D11::{
    D3D11_BIND_RENDER_TARGET, D3D11_SUBRESOURCE_DATA, D3D11_TEXTURE2D_DESC, D3D11_USAGE_DEFAULT,
    ID3D11Texture2D,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::core::Error;
use yncorkit_video::Result;
use yncorkit_video::device::Device;

pub fn texture(device: &Device, (width, height): (u32, u32), pixels: &[u8]) -> Result<ID3D11Texture2D> {
    if pixels.len() < width as usize * height as usize * 4 {
        return Err(Error::empty());
    }
    let details = D3D11_TEXTURE2D_DESC {
        Width: width,
        Height: height,
        MipLevels: 1,
        ArraySize: 1,
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Usage: D3D11_USAGE_DEFAULT,
        BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
        CPUAccessFlags: 0,
        MiscFlags: 0,
    };
    let content = D3D11_SUBRESOURCE_DATA {
        pSysMem: pixels.as_ptr().cast(),
        SysMemPitch: width * 4,
        SysMemSlicePitch: 0,
    };
    let mut texture = None;
    unsafe { device.device.CreateTexture2D(&details, Some(&content), Some(&mut texture)) }?;
    texture.ok_or_else(Error::empty)
}

pub fn refill(device: &Device, texture: &ID3D11Texture2D, width: u32, pixels: &[u8]) {
    let content = pixels.as_ptr().cast();
    unsafe { device.context.UpdateSubresource(texture, 0, None, content, width * 4, 0) };
}
