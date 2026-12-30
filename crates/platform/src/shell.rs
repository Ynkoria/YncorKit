use crate::Result;
use crate::com::ComSession;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{CloseHandle, ERROR_CANCELLED, FILETIME, HANDLE, HWND, WAIT_OBJECT_0, WIN32_ERROR};
use windows::Win32::System::Com::COINIT_APARTMENTTHREADED;
use windows::Win32::System::RestartManager::{
    CCH_RM_SESSION_KEY, RM_UNIQUE_PROCESS, RmEndSession, RmRegisterResources, RmRestart,
    RmShutdown, RmStartSession,
};
use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, WaitForSingleObject,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput,
    VIRTUAL_KEY, VK_B, VK_CONTROL, VK_LWIN, VK_SHIFT,
};
use windows::Win32::UI::Shell::{
    SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetShellWindow, GetWindowThreadProcessId, SW_HIDE, SW_SHOWNORMAL,
};
use windows::core::{Error, HSTRING, PCWSTR, PWSTR, w};

const TASKBAR_LIMIT: Duration = Duration::from_secs(10);

pub fn system_folder() -> PathBuf {
    let mut buffer = [0u16; 260];
    let length = unsafe { GetSystemDirectoryW(Some(&mut buffer)) } as usize;
    String::from_utf16_lossy(&buffer[..length.min(buffer.len())]).into()
}

pub fn open(target: &str, wait: Option<Duration>) -> Result<bool> {
    let _session = ComSession::open(COINIT_APARTMENTTHREADED);
    let target = HSTRING::from(target);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpFile: PCWSTR(target.as_ptr()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    unsafe { ShellExecuteExW(&mut info) }?;
    if info.hProcess.is_invalid() {
        return Ok(true);
    }
    let limit = wait.unwrap_or_default().as_millis() as u32;
    let finished = unsafe { WaitForSingleObject(info.hProcess, limit) } == WAIT_OBJECT_0;
    unsafe { CloseHandle(info.hProcess) }?;
    Ok(finished || wait.is_none())
}

pub fn open_raised(target: &str) -> Result<()> {
    let _session = ComSession::open(COINIT_APARTMENTTHREADED);
    let target = HSTRING::from(target);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(target.as_ptr()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    match unsafe { ShellExecuteExW(&mut info) } {
        Err(error) if error.code() != ERROR_CANCELLED.to_hresult() => Err(error),
        _ => Ok(()),
    }
}

pub fn start_service(name: &str, limit: Duration) -> Result<bool> {
    let _session = ComSession::open(COINIT_APARTMENTTHREADED);
    let program = HSTRING::from(system_folder().join("net.exe").as_os_str());
    let arguments = HSTRING::from(format!("start {name}"));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(program.as_ptr()),
        lpParameters: PCWSTR(arguments.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    if let Err(error) = unsafe { ShellExecuteExW(&mut info) } {
        let was_declined = error.code() == ERROR_CANCELLED.to_hresult();
        return if was_declined { Ok(false) } else { Err(error) };
    }
    if !info.hProcess.is_invalid() {
        unsafe { WaitForSingleObject(info.hProcess, limit.as_millis() as u32) };
        unsafe { CloseHandle(info.hProcess) }?;
    }
    Ok(true)
}

pub fn restart_explorer() -> Result<bool> {
    let shell = unsafe { GetShellWindow() };
    if !shell.is_invalid() {
        restart_process(shell)?;
    }
    if wait_for_taskbar() {
        return Ok(true);
    }
    let explorer = system_folder().with_file_name("explorer.exe");
    open(&explorer.to_string_lossy(), None)?;
    Ok(wait_for_taskbar())
}

fn wait_for_taskbar() -> bool {
    let start = Instant::now();
    while start.elapsed() < TASKBAR_LIMIT {
        if !unsafe { GetShellWindow() }.is_invalid() {
            return true;
        }
        thread::sleep(Duration::from_millis(100));
    }
    false
}

fn restart_process(window: HWND) -> Result<()> {
    let process = process_of(window)?;
    let (mut session, mut key) = (0, [0u16; CCH_RM_SESSION_KEY as usize + 1]);
    unsafe { RmStartSession(&mut session, None, PWSTR(key.as_mut_ptr())) }.ok()?;
    let result = unsafe {
        match RmRegisterResources(session, None, Some(&[process]), None) {
            WIN32_ERROR(0) => {
                let stopped = RmShutdown(session, 0, None);
                let started = RmRestart(session, None, None);
                stopped.ok().and(started.ok())
            }
            error => error.ok(),
        }
    };
    let _ = unsafe { RmEndSession(session) };
    result
}

fn process_of(window: HWND) -> Result<RM_UNIQUE_PROCESS> {
    let mut id = 0;
    unsafe { GetWindowThreadProcessId(window, Some(&mut id)) };
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id) }?;
    let started = start_time(handle);
    unsafe { CloseHandle(handle) }?;
    Ok(RM_UNIQUE_PROCESS {
        dwProcessId: id,
        ProcessStartTime: started?,
    })
}

fn start_time(process: HANDLE) -> Result<FILETIME> {
    let mut times = [FILETIME::default(); 4];
    let [created, exited, kernel, user] = &mut times;
    unsafe { GetProcessTimes(process, created, exited, kernel, user) }?;
    Ok(times[0])
}

pub fn refresh_display() -> Result<()> {
    let keys = [VK_LWIN, VK_CONTROL, VK_SHIFT, VK_B];
    let pressed = keys.map(|key| key_event(key, KEYBD_EVENT_FLAGS(0)));
    let released = keys.map(|key| key_event(key, KEYEVENTF_KEYUP));
    let events: Vec<_> = pressed.into_iter().chain(released.into_iter().rev()).collect();
    let sent = unsafe { SendInput(&events, size_of::<INPUT>() as i32) };
    if sent as usize == events.len() {
        Ok(())
    } else {
        Err(Error::from_thread())
    }
}

fn key_event(key: VIRTUAL_KEY, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: key,
                dwFlags: flags,
                ..Default::default()
            },
        },
    }
}
