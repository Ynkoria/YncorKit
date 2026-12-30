use std::fs;
use std::io;
use std::path::PathBuf;
use yncorkit_platform::folders;

const NAME: &str = "replay";

pub fn new_replay_folder() -> io::Result<PathBuf> {
    forget_replay()?;
    let folder = folder()?;
    fs::create_dir_all(&folder)?;
    Ok(folder)
}

pub fn forget_replay() -> io::Result<()> {
    match fs::remove_dir_all(folder()?) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

fn folder() -> io::Result<PathBuf> {
    Ok(folders::app_data().map_err(io::Error::other)?.join(NAME))
}
