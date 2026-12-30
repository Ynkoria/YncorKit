use yncorkit_video::Result;
use yncorkit_video::clock::SECOND;
use yncorkit_video::types::SOUND_PACE;
use yncorkit_video::writer::Pair;
use super::process::client_of;
use super::track::Track;
use windows::Win32::Media::Audio::{
    AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM,
    AUDCLNT_STREAMFLAGS_LOOPBACK, AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, EDataFlow, IAudioCaptureClient,
    IAudioClient, IMMDeviceEnumerator, MMDeviceEnumerator, WAVE_FORMAT_PCM, WAVEFORMATEX, eCapture,
    eConsole, eRender,
};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
use windows::core::HSTRING;

const ROOM: i64 = SECOND;

#[derive(Clone, Debug)]
pub enum Origin {
    Computer,
    App(u32),
    Microphone(Option<String>),
}

pub struct Source {
    client: IAudioClient,
    reader: IAudioCaptureClient,
}

unsafe impl Send for Source {}

impl Source {
    pub fn open(origin: &Origin) -> Result<Self> {
        let format = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_PCM as u16,
            nChannels: 2,
            nSamplesPerSec: SOUND_PACE,
            nAvgBytesPerSec: SOUND_PACE * 4,
            nBlockAlign: 4,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        let mut flags = AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
        if !matches!(origin, Origin::Microphone(_)) {
            flags |= AUDCLNT_STREAMFLAGS_LOOPBACK;
        }
        unsafe {
            let client = match origin {
                Origin::App(process) => client_of(*process)?,
                Origin::Computer => client_at(eRender, None)?,
                Origin::Microphone(device) => client_at(eCapture, device.as_deref())?,
            };
            client.Initialize(AUDCLNT_SHAREMODE_SHARED, flags, ROOM, 0, &format, None)?;
            let reader = client.GetService()?;
            client.Start()?;
            Ok(Self { client, reader })
        }
    }

    pub fn read(&self, track: &mut Track, place: impl Fn(i64) -> Option<i64>) -> Result<()> {
        while unsafe { self.reader.GetNextPacketSize() }? > 0 {
            let (mut data, mut count, mut flags, mut time) = (std::ptr::null_mut(), 0, 0, 0);
            unsafe {
                self.reader.GetBuffer(&mut data, &mut count, &mut flags, None, Some(&mut time))?;
                let is_silent = flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0;
                if let Some(place) = place(time as i64).filter(|_| !is_silent && !data.is_null()) {
                    let sound = std::slice::from_raw_parts(data.cast::<Pair>(), count as usize);
                    track.add(place, sound.iter().copied());
                }
                self.reader.ReleaseBuffer(count)?;
            }
        }
        Ok(())
    }
}

unsafe fn client_at(direction: EDataFlow, wanted: Option<&str>) -> Result<IAudioClient> {
    unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let chosen = wanted.and_then(|id| devices.GetDevice(&HSTRING::from(id)).ok());
        let chosen = chosen.and_then(|device| device.Activate(CLSCTX_ALL, None).ok());
        match chosen {
            Some(client) => Ok(client),
            None => devices.GetDefaultAudioEndpoint(direction, eConsole)?.Activate(CLSCTX_ALL, None),
        }
    }
}

impl Drop for Source {
    fn drop(&mut self) {
        let _ = unsafe { self.client.Stop() };
    }
}
