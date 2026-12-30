use crate::ProgramUse;
use crate::program::programs;
use std::thread;
use std::time::{Duration, Instant};
use yncorkit_platform::disk::{disk_space, windows_drive};
use yncorkit_platform::drive::Drive;
use yncorkit_platform::load::{ProcessorTimes, memory, saves_power, time_since_start};
use yncorkit_platform::process;
use yncorkit_startup::{Impact, startup_apps};

const SPAN: Duration = Duration::from_millis(1500);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Measurement {
    pub processor: Option<f32>,
    pub memory: Option<f32>,
    pub memory_size: Option<(u64, u64)>,
    pub disk_busy: Option<f32>,
    pub disk_free: Option<u64>,
    pub disk_size: Option<u64>,
    pub spinning_disk: Option<bool>,
    pub saves_power: Option<bool>,
    pub running_for: Duration,
    pub startup_apps: usize,
    pub heavy_startup: bool,
    pub programs: Vec<ProgramUse>,
}

impl Measurement {
    pub fn take() -> Self {
        let apps = startup_apps();
        let enabled = || apps.iter().filter(|app| app.enabled);
        let is_heavy = |impact| impact == Impact::High;
        let drive = Drive::open(&windows_drive()).ok();
        let drive_times = || drive.as_ref().and_then(|drive| drive.times().ok());
        let start = Instant::now();
        let (processor, disk, processes) =
            (ProcessorTimes::read().ok(), drive_times(), process::running());
        thread::sleep(SPAN);
        let (processor_now, disk_now, processes_now) =
            (ProcessorTimes::read().ok(), drive_times(), process::running());
        let cores = thread::available_parallelism().map_or(1, |cores| cores.get() as u32);
        let (memory, space) = (memory().ok(), disk_space(&windows_drive()).ok());
        Self {
            processor: processor_now.zip(processor).and_then(|(now, then)| now.use_since(then)),
            memory: memory.map(|memory| memory.used as f32 / memory.total as f32),
            memory_size: memory.map(|memory| (memory.used, memory.total)),
            disk_busy: disk_now.zip(disk).and_then(|(now, then)| now.busy_since(then)),
            disk_free: space.as_ref().map(|space| space.free),
            disk_size: space.as_ref().map(|space| space.total),
            spinning_disk: drive.as_ref().and_then(|drive| drive.is_spinning().ok()),
            saves_power: saves_power(),
            running_for: time_since_start(),
            startup_apps: enabled().count(),
            heavy_startup: enabled().any(|app| app.usage.is_some_and(|usage| is_heavy(usage.impact()))),
            programs: programs(&processes, &processes_now, start.elapsed() * cores),
        }
    }
}
