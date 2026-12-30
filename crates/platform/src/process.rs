use std::path::PathBuf;
use std::time::{Duration, SystemTime};
use crate::time::from_filetime;
use windows::Win32::Foundation::{CloseHandle, FILETIME, HANDLE};
use windows::Win32::System::ProcessStatus::{
    EnumProcesses, GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX, PROCESS_MEMORY_COUNTERS_EX2,
};
use windows::Win32::System::Threading::{
    GetProcessHandleCount, GetProcessTimes, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    QueryFullProcessImageNameW,
};
use windows::core::PWSTR;

const FIRST_COUNT: usize = 1024;
const MAX_PATH_LENGTH: usize = 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Process {
    pub id: u32,
    pub program: PathBuf,
    pub memory: u64,
    pub reserved: u64,
    pub processor: Duration,
    pub age: Duration,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OwnUse {
    pub memory: u64,
    pub reserved: u64,
    pub processor: Duration,
    pub age: Duration,
    pub handles: u32,
}

pub(crate) struct Handle(pub HANDLE);

impl Drop for Handle {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}

pub fn running() -> Vec<Process> {
    ids().into_iter().filter_map(read).collect()
}

fn ids() -> Vec<u32> {
    let mut ids = vec![0_u32; FIRST_COUNT];
    loop {
        let (size, mut used) = (size_of_val(ids.as_slice()) as u32, 0);
        if unsafe { EnumProcesses(ids.as_mut_ptr(), size, &mut used) }.is_err() {
            return Vec::new();
        }
        if used < size {
            ids.truncate(used as usize / size_of::<u32>());
            return ids;
        }
        ids.resize(ids.len() * 2, 0);
    }
}

pub fn program_of(id: u32) -> Option<PathBuf> {
    program(&open(id)?)
}

pub fn own_use() -> Option<OwnUse> {
    let own = program_of(std::process::id())?;
    let parts = ids().into_iter().filter_map(open).filter(|process| program(process).as_ref() == Some(&own));
    parts.filter_map(|process| use_of(&process)).reduce(|all, part| OwnUse {
        memory: all.memory + part.memory,
        reserved: all.reserved + part.reserved,
        processor: all.processor + part.processor,
        age: all.age.max(part.age),
        handles: all.handles + part.handles,
    })
}

fn use_of(process: &Handle) -> Option<OwnUse> {
    let (processor, age) = times(process)?;
    let mut handles = 0;
    unsafe { GetProcessHandleCount(process.0, &mut handles) }.ok()?;
    Some(OwnUse {
        memory: memory_in_use(process)?,
        reserved: reserved_memory(process)?,
        processor,
        age,
        handles,
    })
}

fn memory_in_use(process: &Handle) -> Option<u64> {
    let mut counters = PROCESS_MEMORY_COUNTERS_EX2::default();
    let whole = size_of_val(&counters) as u32;
    let is_known = unsafe { GetProcessMemoryInfo(process.0, (&raw mut counters).cast(), whole) }.is_ok();
    if is_known {
        return Some(counters.PrivateWorkingSetSize as u64);
    }
    let mut counters = PROCESS_MEMORY_COUNTERS_EX::default();
    let size = size_of_val(&counters) as u32;
    unsafe { GetProcessMemoryInfo(process.0, (&raw mut counters).cast(), size) }.ok()?;
    Some(counters.WorkingSetSize as u64)
}

fn open(id: u32) -> Option<Handle> {
    unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id) }.ok().map(Handle)
}

fn program(process: &Handle) -> Option<PathBuf> {
    let mut path = [0_u16; MAX_PATH_LENGTH];
    let mut length = path.len() as u32;
    let target = PWSTR(path.as_mut_ptr());
    unsafe { QueryFullProcessImageNameW(process.0, PROCESS_NAME_WIN32, target, &mut length) }.ok()?;
    Some(String::from_utf16_lossy(&path[..length as usize]).into())
}

fn read(id: u32) -> Option<Process> {
    let process = open(id)?;
    let program = program(&process)?;
    let (processor, age) = times(&process)?;
    Some(Process {
        id,
        program,
        memory: memory_in_use(&process)?,
        reserved: reserved_memory(&process)?,
        processor,
        age,
    })
}

fn times(process: &Handle) -> Option<(Duration, Duration)> {
    let [mut started, mut ended, mut kernel, mut user] = [FILETIME::default(); 4];
    unsafe { GetProcessTimes(process.0, &mut started, &mut ended, &mut kernel, &mut user) }.ok()?;
    let started = from_filetime(ticks(started));
    let processor = Duration::from_nanos((ticks(kernel) + ticks(user)).saturating_mul(100));
    Some((processor, SystemTime::now().duration_since(started).unwrap_or_default()))
}

fn reserved_memory(process: &Handle) -> Option<u64> {
    let mut counters = PROCESS_MEMORY_COUNTERS_EX::default();
    let size = size_of_val(&counters) as u32;
    unsafe { GetProcessMemoryInfo(process.0, (&raw mut counters).cast(), size) }.ok()?;
    Some(counters.PrivateUsage as u64)
}

fn ticks(time: FILETIME) -> u64 {
    (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_program_is_found() -> std::io::Result<()> {
        let program = std::env::current_exe()?;
        let found = running().into_iter().find(|process| process.program == program);
        assert!(found.is_some_and(|process| process.memory > 0));
        let own = own_use();
        assert!(own.is_some_and(|own| own.memory > 0 && own.reserved > 0 && own.handles > 0));
        Ok(())
    }
}
