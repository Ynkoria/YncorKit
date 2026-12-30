mod unfinished;

pub use unfinished::{forget_video, keep_video, new_recording, new_video, unfinished_videos};

use std::fs::{self, DirEntry};
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use unfinished::UNFINISHED;
use yncorkit_platform::file::{FoundFile, is_real_folder};
use yncorkit_platform::{folders, recycle_bin};

#[derive(Clone, Debug, PartialEq)]
pub struct Video {
    pub path: PathBuf,
    pub folder: Option<PathBuf>,
    pub name: String,
    pub size: u64,
    pub modified: SystemTime,
}

pub fn videos_folder() -> io::Result<PathBuf> {
    let folder = folders::app_data().map_err(io::Error::other)?.join("videos");
    fs::create_dir_all(&folder)?;
    Ok(folder)
}

pub fn videos() -> io::Result<Vec<Video>> {
    let entries = fs::read_dir(videos_folder()?)?.collect::<io::Result<Vec<_>>>()?;
    let mut found: Vec<_> = entries.iter().filter_map(video_of).collect();
    found.sort_by(|first, second| second.name.cmp(&first.name));
    Ok(found)
}

pub fn remove_video(video: &Video) -> io::Result<()> {
    let root = videos_folder()?;
    let sent = match &video.folder {
        Some(folder) => recycle_bin::send_folder(folder, size_of_folder(folder), &root),
        None => {
            let details = fs::metadata(&video.path)?;
            let modified = details.modified()?;
            let file = FoundFile { path: video.path.clone(), size: details.len(), modified };
            recycle_bin::send(&file, &root)
        }
    };
    sent.map(|_| ()).map_err(|reason| io::Error::other(format!("{reason:?}")))
}

fn video_of(entry: &DirEntry) -> Option<Video> {
    let (path, details) = (entry.path(), entry.metadata().ok()?);
    if is_real_folder(&details) && !path.ends_with(UNFINISHED) {
        let name = path.file_name()?.to_string_lossy().into_owned();
        let size = size_of_folder(&path);
        let file = main_file(&path)?;
        let modified = fs::metadata(&file).and_then(|details| details.modified()).unwrap_or(UNIX_EPOCH);
        return Some(Video { path: file, folder: Some(path), name, size, modified });
    }
    let name = path.file_stem()?.to_string_lossy().into_owned();
    let modified = details.modified().unwrap_or(UNIX_EPOCH);
    is_video(&path).then_some(Video { path, folder: None, name, size: details.len(), modified })
}

fn main_file(folder: &Path) -> Option<PathBuf> {
    files(folder).map(|(path, _)| path).filter(|path| is_video(path)).min()
}

fn size_of_folder(folder: &Path) -> u64 {
    files(folder).map(|(_, size)| size).sum()
}

fn files(folder: &Path) -> impl Iterator<Item = (PathBuf, u64)> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    entries.filter_map(|entry| {
        let details = entry.metadata().ok().filter(fs::Metadata::is_file)?;
        Some((entry.path(), details.len()))
    })
}

fn is_video(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "mp4")
}
