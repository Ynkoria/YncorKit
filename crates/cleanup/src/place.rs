use crate::browsers;
use serde::Deserialize;
use std::path::PathBuf;
use yncorkit_platform::{Result, folders};
use yncorkit_risk::{Operation, Step, Undo};

const SHADER_CACHES: [&str; 9] = [
    "D3DSCache",
    "NVIDIA/DXCache",
    "NVIDIA/GLCache",
    "AMD/DxCache",
    "AMD/DxcCache",
    "AMD/GLCache",
    "AMD/VkCache",
    "Intel/ShaderCache",
    "NVIDIA Corporation/NV_Cache",
];
const LOW_SHADER_CACHES: [&str; 3] = [
    "NVIDIA/PerDriverVersion/DXCache",
    "NVIDIA/PerDriverVersion/GLCache",
    "Intel/ShaderCache",
];
const CRASH_REPORTS: [&str; 3] = [
    "CrashDumps",
    "Microsoft/Windows/WER/ReportArchive",
    "Microsoft/Windows/WER/ReportQueue",
];

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Root {
    pub path: PathBuf,
    pub lock: Option<PathBuf>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    UserTemp,
    BrowserCache,
    BrowserCookies,
    ShaderCache,
    CrashReports,
    Downloads,
    LargeFiles,
    RecycleBin,
    WindowsUpdate,
    WindowsLogs,
    OldWindows,
}

impl Place {
    pub fn name(self) -> &'static str {
        match self {
            Self::UserTemp => "user_temp",
            Self::BrowserCache => "browser_cache",
            Self::BrowserCookies => "browser_cookies",
            Self::ShaderCache => "shader_cache",
            Self::CrashReports => "crash_reports",
            Self::Downloads => "downloads",
            Self::LargeFiles => "large_files",
            Self::RecycleBin => "recycle_bin",
            Self::WindowsUpdate => "windows_update",
            Self::WindowsLogs => "windows_logs",
            Self::OldWindows => "old_windows",
        }
    }

    pub fn is_personal(self) -> bool {
        self.goes_to_bin() || matches!(self, Self::BrowserCookies | Self::RecycleBin)
    }

    pub fn goes_to_bin(self) -> bool {
        matches!(self, Self::Downloads | Self::LargeFiles)
    }

    pub fn needs_administrator(self) -> bool {
        matches!(self, Self::WindowsUpdate | Self::WindowsLogs | Self::OldWindows)
    }

    pub fn step(self) -> Step {
        if self.needs_administrator() {
            return Step::new(Operation::ChangeWindowsFile);
        }
        if self.goes_to_bin() {
            return Step {
                undo: Undo::Possible,
                personal: true,
                ..Step::new(Operation::MoveFile)
            };
        }
        Step {
            undo: if self.is_personal() { Undo::Impossible } else { Undo::Unneeded },
            personal: self == Self::RecycleBin,
            redoable: self == Self::BrowserCookies,
            ..Step::new(Operation::DeleteFile)
        }
    }

    pub fn min_age_hours(self) -> u64 {
        match self {
            Self::UserTemp => 24,
            Self::Downloads => 30 * 24,
            _ => 0,
        }
    }

    pub fn min_size_megabytes(self) -> u64 {
        if self == Self::LargeFiles { 100 } else { 0 }
    }

    pub fn includes_subfolders(self) -> bool {
        !matches!(self, Self::Downloads | Self::BrowserCookies)
    }

    pub fn accepts(self, name: &str) -> bool {
        match self {
            Self::BrowserCookies => browsers::is_cookie_file(name),
            Self::Downloads | Self::LargeFiles => !name.eq_ignore_ascii_case("desktop.ini"),
            _ => true,
        }
    }

    pub fn roots(self) -> Vec<Root> {
        let paths = match self {
            Self::BrowserCache => return browsers::cache_roots(),
            Self::BrowserCookies => return browsers::cookie_roots(),
            Self::RecycleBin => Ok(Vec::new()),
            Self::UserTemp => folders::local().map(|local| vec![local.join("Temp")]),
            Self::ShaderCache => shader_caches(),
            Self::CrashReports => {
                folders::local().map(|local| CRASH_REPORTS.map(|name| local.join(name)).into())
            }
            Self::Downloads => folders::downloads().map(|folder| vec![folder]),
            Self::LargeFiles => Ok(outermost(folders::personal())),
            Self::WindowsUpdate => {
                folders::windows().map(|windows| vec![windows.join("SoftwareDistribution/Download")])
            }
            Self::WindowsLogs => folders::windows().map(|windows| vec![windows.join("Logs")]),
            Self::OldWindows => {
                folders::windows().map(|windows| vec![windows.with_file_name("Windows.old")])
            }
        };
        let paths = paths.unwrap_or_default().into_iter();
        paths.map(|path| Root { path, lock: None }).collect()
    }
}

fn shader_caches() -> Result<Vec<PathBuf>> {
    let (local, low) = (folders::local()?, folders::local_low()?);
    let paths = SHADER_CACHES.iter().map(|name| local.join(name));
    Ok(paths
        .chain(LOW_SHADER_CACHES.iter().map(|name| low.join(name)))
        .collect())
}

fn outermost(mut paths: Vec<PathBuf>) -> Vec<PathBuf> {
    paths.sort();
    paths.dedup_by(|path, parent| path.starts_with(parent));
    paths
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_personal_folders_are_read_once() {
        let paths = ["C:/a/b", "C:/a", "C:/ab", "C:/a/c"].map(PathBuf::from);
        assert_eq!(outermost(paths.into()), ["C:/a", "C:/ab"].map(PathBuf::from));
    }
}
