use crate::{Outcome, finished};
use std::io;
use std::time::Duration;
use yncorkit_platform::{folders, shell};

const PACKAGE: &str = "Packages/Microsoft.WindowsStore_8wekyb3d8bbwe";
const DOWNLOADS: &str = "ms-windows-store://downloadsandupdates";
const RESET_LIMIT: Duration = Duration::from_secs(90);

pub fn reset_cache() -> io::Result<Outcome> {
    if !is_installed()? {
        return Ok(Outcome::NotInstalled);
    }
    let program = shell::system_folder().join("WSReset.exe");
    finished(shell::open(&program.to_string_lossy(), Some(RESET_LIMIT))?)
}

pub fn open_downloads() -> io::Result<Outcome> {
    if !is_installed()? {
        return Ok(Outcome::NotInstalled);
    }
    finished(shell::open(DOWNLOADS, None)?)
}

fn is_installed() -> io::Result<bool> {
    Ok(folders::local()?.join(PACKAGE).is_dir())
}
