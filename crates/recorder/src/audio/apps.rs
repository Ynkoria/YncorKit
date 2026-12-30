use std::collections::HashMap;
use std::path::Path;
use windows::Win32::Foundation::{CloseHandle, S_OK};
use windows::Win32::Media::Audio::{
    AudioSessionStateActive, AudioSessionStateExpired, DEVICE_STATE_ACTIVE, IAudioSessionControl2,
    IAudioSessionManager2, IMMDeviceEnumerator, MMDeviceEnumerator, eRender,
};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::core::Interface;
use yncorkit_video::Result;
use yncorkit_video::media::MediaSession;

const EMBEDDED: &str = "Msedgewebview2";
const MOST_STEPS: usize = 8;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayingApp {
    pub name: String,
    pub title: Option<String>,
    pub process: u32,
    pub is_playing: bool,
}

impl PlayingApp {
    pub fn title(&self) -> &str {
        self.title.as_deref().unwrap_or(&self.name)
    }
}

pub struct Programs(HashMap<u32, Program>);

struct Program {
    name: String,
    parent: u32,
}

pub fn playing_apps(title_of: impl Fn(u32) -> Option<String>) -> Result<Vec<PlayingApp>> {
    let _session = MediaSession::open()?;
    let mut apps: Vec<PlayingApp> = Vec::new();
    for app in read_apps(&Programs::read()?)? {
        match apps.iter_mut().find(|known| known.name == app.name) {
            Some(known) => known.is_playing |= app.is_playing,
            None => apps.push(PlayingApp { title: title_of(app.process), ..app }),
        }
    }
    apps.sort_by_key(|app| app.title().to_lowercase());
    Ok(apps)
}

pub fn read_apps(programs: &Programs) -> Result<Vec<PlayingApp>> {
    let mut apps: Vec<PlayingApp> = Vec::new();
    for (process, is_playing) in sessions()? {
        let Some((process, name)) = programs.owner(process) else {
            continue;
        };
        match apps.iter_mut().find(|known| known.process == process) {
            Some(known) => known.is_playing |= is_playing,
            None => apps.push(PlayingApp { name, title: None, process, is_playing }),
        }
    }
    Ok(apps)
}

fn sessions() -> Result<Vec<(u32, bool)>> {
    let mut found = Vec::new();
    unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let outputs = devices.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
        for number in 0..outputs.GetCount()? {
            let Ok(manager) = outputs.Item(number)?.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None)
            else {
                continue;
            };
            let sessions = manager.GetSessionEnumerator()?;
            for number in 0..sessions.GetCount()? {
                let session: IAudioSessionControl2 = sessions.GetSession(number)?.cast()?;
                let state = session.GetState()?;
                if state == AudioSessionStateExpired || session.IsSystemSoundsSession() == S_OK {
                    continue;
                }
                if let Ok(process) = session.GetProcessId() {
                    found.push((process, state == AudioSessionStateActive));
                }
            }
        }
    }
    Ok(found)
}

impl Programs {
    pub fn read() -> Result<Self> {
        let mut found = HashMap::new();
        unsafe {
            let list = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)?;
            let mut entry = PROCESSENTRY32W {
                dwSize: size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };
            let mut has_more = Process32FirstW(list, &mut entry).is_ok();
            while has_more {
                let end = entry.szExeFile.iter().position(|letter| *letter == 0);
                let file = String::from_utf16_lossy(&entry.szExeFile[..end.unwrap_or(0)]);
                let program = Program { name: name_of(&file), parent: entry.th32ParentProcessID };
                found.insert(entry.th32ProcessID, program);
                has_more = Process32NextW(list, &mut entry).is_ok();
            }
            let _ = CloseHandle(list);
        }
        Ok(Self(found))
    }

    pub fn is_running(&self, process: u32) -> bool {
        self.0.contains_key(&process)
    }

    fn owner(&self, process: u32) -> Option<(u32, String)> {
        let (mut id, mut program) = (process, self.0.get(&process)?);
        for _ in 0..MOST_STEPS {
            let Some(parent) = self.0.get(&program.parent) else {
                break;
            };
            if parent.name != program.name && program.name != EMBEDDED {
                break;
            }
            (id, program) = (program.parent, parent);
        }
        (id != 0 && id != std::process::id()).then(|| (id, program.name.clone()))
    }
}

fn name_of(file: &str) -> String {
    let name = Path::new(file).file_stem().unwrap_or_default().to_string_lossy();
    let mut letters = name.chars();
    letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sound_belongs_to_the_program_that_started_it() {
        let program = |file: &str, parent| Program { name: name_of(file), parent };
        let programs = Programs(HashMap::from([
            (10, program("explorer.exe", 1)),
            (20, program("chrome.exe", 10)),
            (21, program("chrome.exe", 20)),
            (30, program("whatsapp.exe", 10)),
            (31, program("msedgewebview2.exe", 30)),
            (32, program("msedgewebview2.exe", 31)),
        ]));
        let owner = |process| programs.owner(process);
        assert_eq!(owner(21), Some((20, "Chrome".to_owned())));
        assert_eq!(owner(32), Some((30, "Whatsapp".to_owned())));
        assert_eq!((owner(10), owner(99)), (Some((10, "Explorer".to_owned())), None));
    }
}
