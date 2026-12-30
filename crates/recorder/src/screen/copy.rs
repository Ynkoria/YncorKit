use windows::Win32::Graphics::Direct3D11::{
    D3D11_BIND_RENDER_TARGET, D3D11_TEXTURE2D_DESC, D3D11_USAGE_DEFAULT, ID3D11Texture2D,
};
use windows::core::Error;
use yncorkit_video::Result;
use yncorkit_video::device::Device;

pub fn copy_like(
    device: &Device,
    frame: &ID3D11Texture2D,
    kept: &mut Option<ID3D11Texture2D>,
) -> Result<()> {
    let wanted = details_of(frame);
    let fits = |known: &ID3D11Texture2D| {
        let known = details_of(known);
        (known.Width, known.Height, known.Format) == (wanted.Width, wanted.Height, wanted.Format)
    };
    let picture = match kept.as_ref().filter(|known| fits(known)) {
        Some(known) => known.clone(),
        None => kept.insert(texture_like(device, wanted)?).clone(),
    };
    unsafe { device.context.CopyResource(&picture, frame) };
    Ok(())
}

pub fn size_of_picture(picture: &ID3D11Texture2D) -> (i32, i32) {
    let details = details_of(picture);
    (details.Width as i32, details.Height as i32)
}

fn details_of(texture: &ID3D11Texture2D) -> D3D11_TEXTURE2D_DESC {
    let mut details = D3D11_TEXTURE2D_DESC::default();
    unsafe { texture.GetDesc(&mut details) };
    details
}

fn texture_like(device: &Device, wanted: D3D11_TEXTURE2D_DESC) -> Result<ID3D11Texture2D> {
    let details = D3D11_TEXTURE2D_DESC {
        Usage: D3D11_USAGE_DEFAULT,
        BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
        CPUAccessFlags: 0,
        MiscFlags: 0,
        ..wanted
    };
    let mut texture = None;
    unsafe { device.device.CreateTexture2D(&details, None, Some(&mut texture)) }?;
    texture.ok_or_else(Error::empty)
}
