use crate::Result;
use crate::com::ComSession;
use std::sync::OnceLock;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::Builder;
use super::tone::{Cue, PACE};
use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows::Win32::Media::Audio::{
    AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM,
    AUDCLNT_STREAMFLAGS_EVENTCALLBACK, AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, IAudioClient,
    IAudioRenderClient, IMMDeviceEnumerator, MMDeviceEnumerator, WAVEFORMATEX, eConsole, eRender,
};
use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance};
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
use windows::core::Error;

const FLOAT: u16 = 3;
const SIDES: usize = 2;
const ROOM: i64 = 400_000;
const AHEAD: u32 = PACE / 50;
const REST: usize = PACE as usize * 2;
const PATIENCE: u32 = 500;

static WISHES: OnceLock<Option<Sender<Wish>>> = OnceLock::new();

enum Wish {
    Play(Cue, f32),
    Hush,
}

pub fn play(cue: Cue, loudness: f32) {
    send(Wish::Play(cue, loudness));
}

pub fn hush() {
    if WISHES.get().is_some() {
        send(Wish::Hush);
    }
}

fn send(wish: Wish) {
    if let Some(wishes) = WISHES.get_or_init(start) {
        let _ = wishes.send(wish);
    }
}

fn start() -> Option<Sender<Wish>> {
    let (sender, receiver) = channel();
    let thread = Builder::new().name("cues".to_owned()).spawn(move || {
        let _com = ComSession::open(COINIT_MULTITHREADED);
        while let Ok(wish) = receiver.recv() {
            let mut voices = Voices::default();
            voices.follow(wish);
            if !voices.list.is_empty() && Speaker::open().and_then(|speaker| speaker.play(voices, &receiver)).is_err() {
                while receiver.try_recv().is_ok() {}
            }
        }
    });
    thread.ok().map(|_| sender)
}

struct Voice {
    cue: Cue,
    loudness: f32,
    sound: Vec<f32>,
    place: usize,
}

#[derive(Default)]
struct Voices {
    list: Vec<Voice>,
}

impl Voices {
    fn follow(&mut self, wish: Wish) {
        match wish {
            Wish::Hush => self.list.clear(),
            Wish::Play(cue, loudness) => {
                let is_heard = self.list.iter().any(|voice| voice.cue == cue);
                if !is_heard {
                    self.list.push(Voice { cue, loudness, sound: cue.sound(), place: 0 });
                }
            }
        }
    }

    fn fill(&mut self, frames: &mut [[f32; SIDES]]) {
        for frame in frames {
            let sum: f32 = self.list.iter_mut().map(Voice::next).sum();
            *frame = [sum.clamp(-1., 1.); SIDES];
        }
        self.list.retain(|voice| voice.place < voice.sound.len());
    }
}

impl Voice {
    fn next(&mut self) -> f32 {
        let sample = self.sound.get(self.place).copied().unwrap_or_default();
        self.place += 1;
        sample * self.loudness
    }
}

struct Turn(HANDLE);

impl Drop for Turn {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}

struct Speaker {
    client: IAudioClient,
    writer: IAudioRenderClient,
    size: u32,
    turn: Turn,
}

impl Speaker {
    fn open() -> Result<Self> {
        let block = (SIDES * size_of::<f32>()) as u16;
        let format = WAVEFORMATEX {
            wFormatTag: FLOAT,
            nChannels: SIDES as u16,
            nSamplesPerSec: PACE,
            nAvgBytesPerSec: PACE * u32::from(block),
            nBlockAlign: block,
            wBitsPerSample: 32,
            cbSize: 0,
        };
        let flags = AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM
            | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY
            | AUDCLNT_STREAMFLAGS_EVENTCALLBACK;
        unsafe {
            let devices: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let device = devices.GetDefaultAudioEndpoint(eRender, eConsole)?;
            let client: IAudioClient = device.Activate(CLSCTX_ALL, None)?;
            client.Initialize(AUDCLNT_SHAREMODE_SHARED, flags, ROOM, 0, &format, None)?;
            let turn = Turn(CreateEventW(None, false, false, None)?);
            client.SetEventHandle(turn.0)?;
            let (writer, size) = (client.GetService()?, client.GetBufferSize()?);
            Ok(Self { client, writer, size, turn })
        }
    }

    fn play(&self, mut voices: Voices, wishes: &Receiver<Wish>) -> Result<()> {
        self.write(&mut voices)?;
        unsafe { self.client.Start() }?;
        let mut quiet = 0;
        while quiet < REST {
            if unsafe { WaitForSingleObject(self.turn.0, PATIENCE) } != WAIT_OBJECT_0 {
                return Err(Error::empty());
            }
            for wish in wishes.try_iter() {
                voices.follow(wish);
            }
            let is_quiet = voices.list.is_empty();
            let written = self.write(&mut voices)?;
            quiet = if is_quiet { quiet + written } else { 0 };
        }
        Ok(())
    }

    fn write(&self, voices: &mut Voices) -> Result<usize> {
        unsafe {
            let waiting = self.client.GetCurrentPadding()?;
            let count = AHEAD.max(self.size / 2).min(self.size).saturating_sub(waiting);
            if count == 0 {
                return Ok(0);
            }
            let target = self.writer.GetBuffer(count)?.cast::<[f32; SIDES]>();
            voices.fill(std::slice::from_raw_parts_mut(target, count as usize));
            self.writer.ReleaseBuffer(count, 0)?;
            Ok(count as usize)
        }
    }
}

impl Drop for Speaker {
    fn drop(&mut self) {
        let _ = unsafe { self.client.Stop() };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sound_that_is_still_heard_does_not_start_again() {
        let mut voices = Voices::default();
        voices.follow(Wish::Play(Cue::Done, 1.));
        voices.follow(Wish::Play(Cue::Done, 1.));
        voices.follow(Wish::Play(Cue::Open, 1.));
        assert_eq!(voices.list.len(), 2);
        voices.fill(&mut vec![[0.; SIDES]; PACE as usize]);
        assert!(voices.list.is_empty());
    }

    #[test]
    fn silence_ends_every_sound_at_once() {
        let mut voices = Voices::default();
        voices.follow(Wish::Play(Cue::Open, 1.));
        voices.follow(Wish::Hush);
        let mut frames = vec![[1.; SIDES]; 480];
        voices.fill(&mut frames);
        assert!(frames.iter().flatten().all(|sample| *sample == 0.));
    }
}
