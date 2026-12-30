use crate::Result;
use crate::com::ComSession;
use crate::startup::description;
use std::path::Path;
use windows::Win32::Foundation::{CloseHandle, S_OK};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{
    AudioSessionStateExpired, IAudioSessionControl2, IAudioSessionManager2, IMMDevice,
    IMMDeviceEnumerator, ISimpleAudioVolume, MMDeviceEnumerator, eConsole, eRender,
};
use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::core::{Interface, PWSTR};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Level {
    pub volume: u32,
    pub muted: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Source {
    Output,
    SystemSounds,
    Program(String),
}

#[derive(Clone, Copy, Debug)]
pub enum Change {
    Volume(u32),
    Muted(bool),
}

pub fn read_levels() -> Result<Vec<(Source, Level)>> {
    let _com = ComSession::open(COINIT_MULTITHREADED);
    let device = output()?;
    let endpoint: IAudioEndpointVolume = unsafe { device.Activate(CLSCTX_ALL, None) }?;
    let level = unsafe {
        Level {
            volume: percent(endpoint.GetMasterVolumeLevelScalar()?),
            muted: endpoint.GetMute()?.as_bool(),
        }
    };
    let mut levels = vec![(Source::Output, level)];
    for (source, volume) in sessions(&device)? {
        let level = unsafe {
            Level {
                volume: percent(volume.GetMasterVolume()?),
                muted: volume.GetMute()?.as_bool(),
            }
        };
        if !levels.iter().any(|(known, _)| *known == source) {
            levels.push((source, level));
        }
    }
    Ok(levels)
}

pub fn change_level(source: &Source, change: Change) -> Result<()> {
    let _com = ComSession::open(COINIT_MULTITHREADED);
    let device = output()?;
    let none = std::ptr::null();
    if *source == Source::Output {
        let endpoint: IAudioEndpointVolume = unsafe { device.Activate(CLSCTX_ALL, None) }?;
        return unsafe {
            match change {
                Change::Volume(volume) => endpoint.SetMasterVolumeLevelScalar(part(volume), none),
                Change::Muted(muted) => endpoint.SetMute(muted, none),
            }
        };
    }
    for (_, volume) in sessions(&device)?.into_iter().filter(|(known, _)| known == source) {
        unsafe {
            match change {
                Change::Volume(level) => volume.SetMasterVolume(part(level), none)?,
                Change::Muted(muted) => volume.SetMute(muted, none)?,
            }
        }
    }
    Ok(())
}

fn output() -> Result<IMMDevice> {
    unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        devices.GetDefaultAudioEndpoint(eRender, eConsole)
    }
}

fn sessions(device: &IMMDevice) -> Result<Vec<(Source, ISimpleAudioVolume)>> {
    let mut found = Vec::new();
    unsafe {
        let manager: IAudioSessionManager2 = device.Activate(CLSCTX_ALL, None)?;
        let sessions = manager.GetSessionEnumerator()?;
        for index in 0..sessions.GetCount()? {
            let session: IAudioSessionControl2 = sessions.GetSession(index)?.cast()?;
            if session.GetState()? == AudioSessionStateExpired {
                continue;
            }
            let source = if session.IsSystemSoundsSession() == S_OK {
                Some(Source::SystemSounds)
            } else {
                session.GetProcessId().ok().and_then(program_name).map(Source::Program)
            };
            if let Some(source) = source {
                found.push((source, session.cast()?));
            }
        }
    }
    Ok(found)
}

fn program_name(process: u32) -> Option<String> {
    let mut path = [0; 1024];
    let mut length = path.len() as u32;
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process).ok()?;
        let read = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(path.as_mut_ptr()),
            &mut length,
        );
        let _ = CloseHandle(handle);
        read.ok()?;
    }
    let path = String::from_utf16_lossy(&path[..length as usize]);
    let path = Path::new(&path);
    if let Some(name) = description(path) {
        return Some(name);
    }
    let name = path.file_stem()?.to_string_lossy().into_owned();
    let mut letters = name.chars();
    let first = letters.next()?;
    Some(first.to_uppercase().chain(letters).collect())
}

fn percent(part: f32) -> u32 {
    (part * 100.).round() as u32
}

fn part(percent: u32) -> f32 {
    percent.min(100) as f32 / 100.
}
