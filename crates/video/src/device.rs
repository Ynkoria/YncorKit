use crate::Result;
use windows::Win32::Foundation::{HMODULE, POINT};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN;
use windows::Win32::Graphics::Direct3D11::{
    D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_CREATE_DEVICE_VIDEO_SUPPORT, D3D11_SDK_VERSION,
    D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, ID3D11Multithread,
};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_ERROR_NOT_FOUND, IDXGIAdapter1, IDXGIFactory1, IDXGIOutput1,
};
use windows::Win32::Media::MediaFoundation::{IMFDXGIDeviceManager, MFCreateDXGIDeviceManager};
use windows::core::{Error, Interface};

#[derive(Clone)]
pub struct Device {
    pub device: ID3D11Device,
    pub context: ID3D11DeviceContext,
    pub manager: IMFDXGIDeviceManager,
}

unsafe impl Send for Device {}

impl Device {
    pub fn on(adapter: &IDXGIAdapter1) -> Result<Self> {
        let flags = D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_VIDEO_SUPPORT;
        let (mut device, mut context, mut token, mut manager) = (None, None, 0, None);
        unsafe {
            D3D11CreateDevice(
                adapter,
                D3D_DRIVER_TYPE_UNKNOWN,
                HMODULE::default(),
                flags,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )?;
            MFCreateDXGIDeviceManager(&mut token, &mut manager)?;
        }
        let device = device.ok_or_else(Error::empty)?;
        let context = context.ok_or_else(Error::empty)?;
        let manager = manager.ok_or_else(Error::empty)?;
        unsafe {
            let _ = device.cast::<ID3D11Multithread>()?.SetMultithreadProtected(true);
            manager.ResetDevice(&device, token)?;
        }
        Ok(Self { device, context, manager })
    }

    pub fn first() -> Result<Self> {
        let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1() }?;
        Self::on(&unsafe { factory.EnumAdapters1(0) }?)
    }
}

pub fn output_at(x: i32, y: i32) -> Result<(IDXGIAdapter1, IDXGIOutput1)> {
    let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1() }?;
    let point = POINT { x, y };
    for number in 0.. {
        let Ok(adapter) = (unsafe { factory.EnumAdapters1(number) }) else {
            break;
        };
        for place in 0.. {
            let Ok(output) = (unsafe { adapter.EnumOutputs(place) }) else {
                break;
            };
            let area = unsafe { output.GetDesc() }?.DesktopCoordinates;
            let inside = (area.left..area.right).contains(&point.x)
                && (area.top..area.bottom).contains(&point.y);
            if inside {
                return Ok((adapter, output.cast()?));
            }
        }
    }
    Err(DXGI_ERROR_NOT_FOUND.into())
}
