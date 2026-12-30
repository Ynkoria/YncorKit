use std::path::{Path, PathBuf};
use std::time::Duration;
use yncorkit_platform::process::Process;

const MEGABYTE: u64 = 1024 * 1024;
const HIGH_MEMORY: u64 = 300 * MEGABYTE;
const MEDIUM_MEMORY: u64 = 100 * MEGABYTE;
const HIGH_PROCESSOR: f64 = 0.05;
const MEDIUM_PROCESSOR: f64 = 0.01;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Impact {
    Low,
    Medium,
    High,
}

impl Impact {
    pub fn name(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Usage {
    pub memory: u64,
    pub processor: Duration,
    pub age: Duration,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reach {
    Program(PathBuf),
    Folder(PathBuf),
}

impl Reach {
    pub fn new(program: PathBuf, shared: &[PathBuf]) -> Self {
        let own_folder = program.parent().filter(|folder| {
            let is_windows = shared.first().is_some_and(|windows| is_inside(folder, windows));
            let is_drive = folder.parent().is_none();
            !is_windows && !is_drive && !shared.iter().any(|other| is_same(folder, other))
        });
        match own_folder {
            Some(folder) => Self::Folder(folder.to_owned()),
            None => Self::Program(program),
        }
    }

    fn includes(&self, program: &Path) -> bool {
        match self {
            Self::Program(own) => is_same(own, program),
            Self::Folder(folder) => is_inside(program, folder),
        }
    }
}

impl Usage {
    pub fn of(reach: &Reach, processes: &[Process]) -> Option<Self> {
        let mut usage: Option<Self> = None;
        for process in processes.iter().filter(|process| reach.includes(&process.program)) {
            let usage = usage.get_or_insert_default();
            usage.memory += process.reserved;
            usage.processor += process.processor;
            usage.age = usage.age.max(process.age);
        }
        usage
    }

    fn processor_share(self) -> f64 {
        let age = self.age.as_secs_f64();
        if age > 0. { self.processor.as_secs_f64() / age } else { 0. }
    }

    pub fn is_busy(self) -> bool {
        self.processor_share() >= MEDIUM_PROCESSOR
    }

    pub fn impact(self) -> Impact {
        let share = self.processor_share();
        if self.memory >= HIGH_MEMORY || share >= HIGH_PROCESSOR {
            Impact::High
        } else if self.memory >= MEDIUM_MEMORY || share >= MEDIUM_PROCESSOR {
            Impact::Medium
        } else {
            Impact::Low
        }
    }
}

fn lower(path: &Path) -> PathBuf {
    path.to_string_lossy().to_lowercase().into()
}

fn is_same(first: &Path, second: &Path) -> bool {
    lower(first) == lower(second)
}

fn is_inside(path: &Path, folder: &Path) -> bool {
    lower(path).starts_with(lower(folder))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn process(program: &str, megabytes: u64, seconds: u64) -> Process {
        Process {
            id: 0,
            program: program.into(),
            memory: 0,
            reserved: megabytes * MEGABYTE,
            processor: Duration::from_secs(seconds),
            age: Duration::from_secs(1000),
        }
    }

    #[test]
    fn helpers_in_the_same_folder_are_counted_together() {
        let shared = ["C:\\Windows", "C:\\Program Files"].map(PathBuf::from);
        let processes = [
            process("C:\\Program Files\\Chat\\chat.exe", 80, 1),
            process("c:\\program files\\chat\\app\\helper.exe", 250, 1),
            process("C:\\Program Files\\Chat Two\\chat.exe", 900, 1),
            process("C:\\Windows\\System32\\tray.exe", 5, 1),
            process("C:\\Windows\\System32\\other.exe", 500, 1),
        ];
        let usage = |program: &str| Usage::of(&Reach::new(program.into(), &shared), &processes);
        let chat = usage("C:\\Program Files\\Chat\\chat.exe");
        assert_eq!(chat.map(|usage| usage.memory), Some(330 * MEGABYTE));
        assert_eq!(chat.map(Usage::impact), Some(Impact::High));
        let tray = usage("C:\\Windows\\System32\\tray.exe");
        assert_eq!(tray.map(|usage| usage.memory), Some(5 * MEGABYTE));
        assert_eq!(usage("C:\\Program Files\\Gone\\gone.exe"), None);
        assert_eq!(usage("C:\\Program Files\\loose.exe"), None);
    }

    #[test]
    fn processor_use_raises_the_impact() {
        let impact = |megabytes, seconds| {
            let processes = [process("C:\\Apps\\sync.exe", megabytes, seconds)];
            Usage::of(&Reach::Folder("C:\\Apps".into()), &processes).map(Usage::impact)
        };
        assert_eq!(impact(20, 1), Some(Impact::Low));
        assert_eq!(impact(20, 20), Some(Impact::Medium));
        assert_eq!(impact(20, 60), Some(Impact::High));
        assert_eq!(impact(150, 1), Some(Impact::Medium));
    }
}
