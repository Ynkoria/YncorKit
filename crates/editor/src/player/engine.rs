use yncorkit_video::Result;
use yncorkit_video::device::Device;
use yncorkit_video::media::attributes;
use std::path::{Path, PathBuf};
use std::time::Duration;
use windows::Win32::Foundation::{RECT, S_OK};
use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Media::MediaFoundation::{
    CLSID_MFMediaEngineClassFactory, IMFAttributes, IMFMediaEngine, IMFMediaEngineClassFactory,
    IMFMediaEngineNotify, IMFMediaEngineNotify_Impl, MF_MEDIA_ENGINE_AUDIOONLY,
    MF_MEDIA_ENGINE_CALLBACK,
    MF_MEDIA_ENGINE_DXGI_MANAGER, MF_MEDIA_ENGINE_READY_HAVE_CURRENT_DATA,
    MF_MEDIA_ENGINE_VIDEO_OUTPUT_FORMAT,
};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
use windows::core::{BSTR, Interface, implement};

#[implement(IMFMediaEngineNotify)]
struct Silent;

impl IMFMediaEngineNotify_Impl for Silent_Impl {
    fn EventNotify(&self, _: u32, _: usize, _: u32) -> Result<()> {
        Ok(())
    }
}

pub struct Engine {
    engine: IMFMediaEngine,
    path: Option<PathBuf>,
}

impl Engine {
    pub fn picture(device: &Device) -> Result<Self> {
        let settings = attributes()?;
        let format = DXGI_FORMAT_B8G8R8A8_UNORM.0 as u32;
        unsafe {
            settings.SetUnknown(&MF_MEDIA_ENGINE_DXGI_MANAGER, &device.manager)?;
            settings.SetUINT32(&MF_MEDIA_ENGINE_VIDEO_OUTPUT_FORMAT, format)?;
        }
        Self::open(&settings, 0)
    }

    pub fn sound() -> Result<Self> {
        Self::open(&attributes()?, MF_MEDIA_ENGINE_AUDIOONLY.0 as u32)
    }

    fn open(settings: &IMFAttributes, kind: u32) -> Result<Self> {
        let listener: IMFMediaEngineNotify = Silent.into();
        unsafe {
            settings.SetUnknown(&MF_MEDIA_ENGINE_CALLBACK, &listener)?;
            let factory: IMFMediaEngineClassFactory =
                CoCreateInstance(&CLSID_MFMediaEngineClassFactory, None, CLSCTX_ALL)?;
            let engine = factory.CreateInstance(kind, settings)?;
            engine.SetAutoPlay(false)?;
            Ok(Self { engine, path: None })
        }
    }

    pub fn load(&mut self, path: &Path) -> Result<()> {
        if self.path.as_deref() == Some(path) {
            return Ok(());
        }
        let source = BSTR::from(path.to_string_lossy().as_ref());
        unsafe { self.engine.SetSource(&source) }?;
        self.path = Some(path.to_owned());
        Ok(())
    }

    pub fn is_ready(&self) -> bool {
        let state = i32::from(unsafe { self.engine.GetReadyState() });
        state >= MF_MEDIA_ENGINE_READY_HAVE_CURRENT_DATA.0
    }

    pub fn is_seeking(&self) -> bool {
        unsafe { self.engine.IsSeeking() }.as_bool()
    }

    pub fn is_over(&self) -> bool {
        unsafe { self.engine.IsEnded() }.as_bool()
    }

    pub fn time(&self) -> Duration {
        let time = unsafe { self.engine.GetCurrentTime() };
        Duration::try_from_secs_f64(time).unwrap_or_default()
    }

    pub fn go_to(&self, time: Duration, pace: f64, volume: u32) -> Result<()> {
        unsafe {
            self.engine.SetDefaultPlaybackRate(pace)?;
            self.engine.SetPlaybackRate(pace)?;
            self.engine.SetVolume(f64::from(volume.min(100)) / 100.)?;
        }
        self.jump(time)
    }

    pub fn jump(&self, time: Duration) -> Result<()> {
        unsafe { self.engine.SetCurrentTime(time.as_secs_f64()) }
    }

    pub fn play(&self) -> Result<()> {
        unsafe { self.engine.Play() }
    }

    pub fn pause(&self) -> Result<()> {
        unsafe { self.engine.Pause() }
    }

    pub fn new_frame(&self) -> Option<(u32, u32)> {
        let mut time = 0;
        let (mut width, mut height) = (0, 0);
        unsafe {
            let tick = Interface::vtable(&self.engine).OnVideoStreamTick;
            if tick(self.engine.as_raw(), &mut time) != S_OK {
                return None;
            }
            self.engine.GetNativeVideoSize(Some(&mut width), Some(&mut height)).ok()?;
        }
        (width > 0 && height > 0).then_some((width, height))
    }

    pub fn draw(&self, target: &ID3D11Texture2D, area: RECT) -> Result<()> {
        unsafe { self.engine.TransferVideoFrame(target, None, &area, None) }
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        let _ = unsafe { self.engine.Shutdown() };
    }
}
