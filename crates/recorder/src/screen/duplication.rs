use yncorkit_video::Result;
use yncorkit_video::device::Device;
use super::Pointer;
use super::copy::copy_like;
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
use windows::Win32::Graphics::Dxgi::Common::DXGI_MODE_ROTATION;
use windows::Win32::Graphics::Dxgi::{
    DXGI_ERROR_WAIT_TIMEOUT, DXGI_OUTDUPL_FRAME_INFO, DXGI_OUTDUPL_POINTER_SHAPE_INFO,
    IDXGIOutput1, IDXGIOutputDuplication, IDXGIResource,
};
use windows::core::{Error, Interface};
use std::thread::sleep;
use std::time::Duration;

const TRIES: usize = 10;
const PAUSE: Duration = Duration::from_millis(100);

pub struct Duplication {
    output: IDXGIOutput1,
    device: Device,
    source: Option<IDXGIOutputDuplication>,
    pub picture: Option<ID3D11Texture2D>,
    pub pointer: Pointer,
}

impl Duplication {
    pub fn start(output: IDXGIOutput1, device: Device) -> Result<Self> {
        let source = Some(first_source(&output, &device)?);
        Ok(Self {
            output,
            device,
            source,
            picture: None,
            pointer: Pointer::default(),
        })
    }

    pub fn screen(&self) -> Result<(RECT, DXGI_MODE_ROTATION)> {
        let details = unsafe { self.output.GetDesc() }?;
        Ok((details.DesktopCoordinates, details.Rotation))
    }

    pub fn update(&mut self, wait: u32) -> Result<()> {
        if self.source.is_none() {
            self.source = unsafe { self.output.DuplicateOutput(&self.device.device) }.ok();
        }
        let Some(source) = self.source.clone() else {
            return Ok(());
        };
        let (mut details, mut frame) = (DXGI_OUTDUPL_FRAME_INFO::default(), None);
        match unsafe { source.AcquireNextFrame(wait, &mut details, &mut frame) } {
            Ok(()) => {
                let read = self.read(&source, &details, frame);
                let _ = unsafe { source.ReleaseFrame() };
                read
            }
            Err(error) if error.code() == DXGI_ERROR_WAIT_TIMEOUT => Ok(()),
            Err(_) => {
                self.source = None;
                Ok(())
            }
        }
    }

    fn read(
        &mut self,
        source: &IDXGIOutputDuplication,
        details: &DXGI_OUTDUPL_FRAME_INFO,
        frame: Option<IDXGIResource>,
    ) -> Result<()> {
        if details.LastMouseUpdateTime != 0 {
            self.pointer.is_visible = details.PointerPosition.Visible.as_bool();
            self.pointer.place = details.PointerPosition.Position;
        }
        if details.PointerShapeBufferSize > 0 {
            self.read_shape(source, details.PointerShapeBufferSize)?;
        }
        if details.LastPresentTime != 0 || self.picture.is_none() {
            let frame: ID3D11Texture2D = frame.ok_or_else(Error::empty)?.cast()?;
            copy_like(&self.device, &frame, &mut self.picture)?;
        }
        Ok(())
    }

    fn read_shape(&mut self, source: &IDXGIOutputDuplication, size: u32) -> Result<()> {
        let mut content = vec![0u8; size as usize];
        let mut shape = DXGI_OUTDUPL_POINTER_SHAPE_INFO::default();
        let mut needed = 0;
        let target = content.as_mut_ptr().cast();
        unsafe { source.GetFramePointerShape(size, target, &mut needed, &mut shape) }?;
        self.pointer.change_shape(&shape, &content);
        Ok(())
    }
}

fn first_source(output: &IDXGIOutput1, device: &Device) -> Result<IDXGIOutputDuplication> {
    for _ in 1..TRIES {
        if let Ok(source) = unsafe { output.DuplicateOutput(&device.device) } {
            return Ok(source);
        }
        sleep(PAUSE);
    }
    unsafe { output.DuplicateOutput(&device.device) }
}
