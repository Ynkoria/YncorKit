use gpui::App;
use std::path::PathBuf;
use std::{env, fs, io};
use yncorkit_platform::journal;

const FILE_NAME: &str = "THIRD-PARTY-LICENSES.txt";
const TEXT: &str = include_str!("../../../THIRD-PARTY-LICENSES.txt");

pub fn open(cx: &App) {
    match installed_file().map_or_else(temporary_file, Ok) {
        Ok(path) => cx.open_with_system(&path),
        Err(error) => journal::note(format_args!("Could not open the licenses: {error}")),
    }
}

fn installed_file() -> Option<PathBuf> {
    let path = env::current_exe().ok()?.with_file_name(FILE_NAME);
    path.is_file().then_some(path)
}

fn temporary_file() -> io::Result<PathBuf> {
    let path = env::temp_dir().join(format!("YncorKit-{FILE_NAME}"));
    fs::write(&path, TEXT)?;
    Ok(path)
}
