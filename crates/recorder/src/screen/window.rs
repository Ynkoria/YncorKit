use super::copy::copy_like;
use windows::Graphics::Capture::{
    Direct3D11CaptureFramePool, GraphicsCaptureItem, GraphicsCaptureSession,
};
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Graphics::SizeInt32;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
use windows::Win32::Graphics::Dwm::{DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::System::WinRT::Direct3D11::{
    CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess,
};
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
use windows::Win32::UI::WindowsAndMessaging::IsWindow;
use windows::core::{Interface, factory};
use yncorkit_video::Result;
use yncorkit_video::device::Device;

const FORMAT: DirectXPixelFormat = DirectXPixelFormat::B8G8R8A8UIntNormalized;
const SHEETS: i32 = 2;
const PACE: i64 = 10_000;

pub struct WindowCapture {
    handle: isize,
    device: Device,
    target: IDirect3DDevice,
    pool: Direct3D11CaptureFramePool,
    session: GraphicsCaptureSession,
    size: SizeInt32,
    pub picture: Option<ID3D11Texture2D>,
}

impl WindowCapture {
    pub fn start(handle: isize, device: Device, shows_pointer: bool) -> Result<Self> {
        let interop = factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?;
        let item: GraphicsCaptureItem = unsafe { interop.CreateForWindow(window(handle)) }?;
        let source: IDXGIDevice = device.device.cast()?;
        let target = unsafe { CreateDirect3D11DeviceFromDXGIDevice(&source) }?;
        let target: IDirect3DDevice = target.cast()?;
        let size = item.Size()?;
        let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&target, FORMAT, SHEETS, size)?;
        let session = pool.CreateCaptureSession(&item)?;
        session.SetIsCursorCaptureEnabled(shows_pointer)?;
        let _ = session.SetIsBorderRequired(false);
        let _ = session.SetMinUpdateInterval(windows::Foundation::TimeSpan { Duration: PACE });
        session.StartCapture()?;
        Ok(Self { handle, device, target, pool, session, size, picture: None })
    }

    pub fn is_closed(&self) -> bool {
        !unsafe { IsWindow(Some(window(self.handle))) }.as_bool()
    }

    pub fn size(&self) -> (i32, i32) {
        (self.size.Width.max(1), self.size.Height.max(1))
    }

    pub fn place(&self) -> RECT {
        let mut place = RECT::default();
        let target = (&raw mut place).cast();
        let size = size_of::<RECT>() as u32;
        let handle = window(self.handle);
        let _ = unsafe { DwmGetWindowAttribute(handle, DWMWA_EXTENDED_FRAME_BOUNDS, target, size) };
        place
    }

    pub fn update(&mut self) -> Result<()> {
        let mut last = None;
        while let Ok(frame) = self.pool.TryGetNextFrame() {
            last = Some(frame);
        }
        let Some(frame) = last else {
            return Ok(());
        };
        let size = frame.ContentSize()?;
        if size != self.size && size.Width > 0 && size.Height > 0 {
            self.size = size;
            drop(frame);
            return self.pool.Recreate(&self.target, FORMAT, SHEETS, size);
        }
        let access: IDirect3DDxgiInterfaceAccess = frame.Surface()?.cast()?;
        let texture: ID3D11Texture2D = unsafe { access.GetInterface() }?;
        copy_like(&self.device, &texture, &mut self.picture)
    }
}

impl Drop for WindowCapture {
    fn drop(&mut self) {
        let _ = self.session.Close();
        let _ = self.pool.Close();
    }
}

fn window(handle: isize) -> HWND {
    HWND(handle as _)
}
