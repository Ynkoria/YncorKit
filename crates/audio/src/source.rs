use super::ring::Ring;
use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use windows::Win32::Media::Audio::{
    AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM,
    AUDCLNT_STREAMFLAGS_EVENTCALLBACK, AUDCLNT_STREAMFLAGS_LOOPBACK,
    AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, IAudioCaptureClient, IAudioClient, IMMDevice,
    IMMDeviceEnumerator, MMDeviceEnumerator, WAVEFORMATEX, eConsole, eRender,
};
use windows::Win32::Media::Multimedia::WAVE_FORMAT_IEEE_FLOAT;
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, CoTaskMemFree};
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
use windows::core::Result;

const PACE: u32 = 48_000;
const ROOM: i64 = 2_000_000;
const FRAME: u32 = size_of::<[f32; 2]>() as u32;

pub struct Speaker {
    device: IMMDevice,
    name: String,
}

impl Speaker {
    pub fn current() -> Result<Self> {
        unsafe {
            let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let device = devices.GetDefaultAudioEndpoint(eRender, eConsole)?;
            let id = device.GetId()?;
            let name = id.to_string().unwrap_or_default();
            CoTaskMemFree(Some(id.0.cast()));
            Ok(Self { device, name })
        }
    }

    pub fn is_same(&self, other: &Self) -> bool {
        self.name == other.name
    }

    pub fn meter(&self) -> Result<IAudioMeterInformation> {
        unsafe { self.device.Activate(CLSCTX_ALL, None) }
    }
}

struct Signal(HANDLE);

impl Drop for Signal {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}

pub struct Source {
    client: IAudioClient,
    reader: IAudioCaptureClient,
    ready: Signal,
}

impl Source {
    pub fn open(speaker: &Speaker, ring: &Ring) -> Result<Self> {
        let format = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_IEEE_FLOAT as u16,
            nChannels: 2,
            nSamplesPerSec: PACE,
            nAvgBytesPerSec: PACE * FRAME,
            nBlockAlign: FRAME as u16,
            wBitsPerSample: 32,
            cbSize: 0,
        };
        let flags = AUDCLNT_STREAMFLAGS_LOOPBACK
            | AUDCLNT_STREAMFLAGS_EVENTCALLBACK
            | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM
            | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
        unsafe {
            let client: IAudioClient = speaker.device.Activate(CLSCTX_ALL, None)?;
            client.Initialize(AUDCLNT_SHAREMODE_SHARED, flags, ROOM, 0, &format, None)?;
            let ready = Signal(CreateEventW(None, false, false, None)?);
            client.SetEventHandle(ready.0)?;
            let reader = client.GetService()?;
            client.Start()?;
            ring.set_pace(PACE);
            Ok(Self { client, reader, ready })
        }
    }

    pub fn wait(&self, milliseconds: u32) -> bool {
        unsafe { WaitForSingleObject(self.ready.0, milliseconds) == WAIT_OBJECT_0 }
    }

    pub fn read(&self, ring: &Ring) -> Result<bool> {
        let mut is_heard = false;
        while unsafe { self.reader.GetNextPacketSize() }? > 0 {
            let (mut data, mut count, mut flags) = (std::ptr::null_mut(), 0, 0);
            unsafe {
                self.reader.GetBuffer(&mut data, &mut count, &mut flags, None, None)?;
                let is_silent = flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || data.is_null();
                if is_silent {
                    ring.add(std::iter::repeat_n([0.; 2], count as usize));
                } else {
                    let frames = std::slice::from_raw_parts(data.cast::<[f32; 2]>(), count as usize);
                    is_heard |= frames.iter().any(|frame| *frame != [0.; 2]);
                    ring.add(frames.iter().copied());
                }
                self.reader.ReleaseBuffer(count)?;
            }
        }
        Ok(is_heard)
    }
}

impl Drop for Source {
    fn drop(&mut self) {
        let _ = unsafe { self.client.Stop() };
    }
}
