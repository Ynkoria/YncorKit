use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::Duration;
use super::{main_file, videos_folder};
use yncorkit_platform::time::now;

pub const UNFINISHED: &str = "unfinished";

const LIMIT: u32 = 100;
const TRIES: u32 = 20;
const PAUSE: Duration = Duration::from_millis(100);

pub fn new_video() -> io::Result<PathBuf> {
    Ok(unfinished_folder()?.join(format!("{}.mp4", name_of_now())))
}

pub fn new_recording() -> io::Result<PathBuf> {
    let name = name_of_now();
    let folder = unfinished_folder()?.join(&name);
    fs::create_dir(&folder)?;
    Ok(folder.join(format!("{name}.mp4")))
}

pub fn unfinished_videos() -> Vec<PathBuf> {
    let entries = unfinished_folder().and_then(fs::read_dir);
    let paths = entries.into_iter().flatten().flatten().map(|entry| entry.path());
    paths.map(|path| if path.is_dir() { main_file(&path).unwrap_or(path) } else { path }).collect()
}

pub fn keep_video(unfinished: &Path) -> io::Result<PathBuf> {
    let target = videos_folder()?;
    match own_folder(unfinished) {
        Some(folder) => {
            let kept = move_folder(folder, &target)?;
            Ok(kept.join(unfinished.file_name().unwrap_or_default()))
        }
        None => {
            let stem = unfinished.file_stem().unwrap_or_default().to_string_lossy();
            let target = free_file(&target, &stem)?;
            fs::rename(unfinished, &target)?;
            Ok(target)
        }
    }
}

pub fn forget_video(unfinished: &Path) {
    if let Some(folder) = own_folder(unfinished) {
        let _ = fs::remove_dir_all(folder);
    } else if is_unfinished(unfinished) {
        let _ = fs::remove_file(unfinished).or_else(|_| fs::remove_dir(unfinished));
    }
}

fn unfinished_folder() -> io::Result<PathBuf> {
    let folder = videos_folder()?.join(UNFINISHED);
    fs::create_dir_all(&folder)?;
    Ok(folder)
}

fn name_of_now() -> String {
    let time = now();
    format!("{} {:02}-{:02}-{:02}", time.date(), time.hour, time.minute, time.second)
}

fn is_unfinished(path: &Path) -> bool {
    path.parent().is_some_and(|folder| folder.ends_with(UNFINISHED))
}

fn own_folder(video: &Path) -> Option<&Path> {
    video.parent().filter(|folder| is_unfinished(folder))
}

fn move_folder(folder: &Path, target: &Path) -> io::Result<PathBuf> {
    let name = folder.file_name().unwrap_or_default().to_string_lossy();
    let place = names(&name).map(|name| target.join(name)).find(|place| !place.exists());
    let place = place.ok_or(ErrorKind::AlreadyExists)?;
    let mut tries = 0;
    loop {
        match fs::rename(folder, &place) {
            Ok(()) => return Ok(place),
            Err(error) if tries == TRIES => return Err(error),
            Err(_) => tries += 1,
        }
        sleep(PAUSE);
    }
}

fn free_file(folder: &Path, name: &str) -> io::Result<PathBuf> {
    for name in names(name) {
        let path = folder.join(format!("{name}.mp4"));
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(_) => return Ok(path),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    Err(ErrorKind::AlreadyExists.into())
}

fn names(name: &str) -> impl Iterator<Item = String> {
    let first = std::iter::once(name.to_owned());
    first.chain((2..=LIMIT).map(move |number| format!("{name} ({number})")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn in_folder(name: &str, work: impl FnOnce(&Path)) {
        let folder = std::env::temp_dir().join(format!("yncorkit-{name}-{}", std::process::id()));
        assert!(fs::create_dir_all(&folder).is_ok());
        work(&folder);
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_taken_name_gets_a_number() {
        in_folder("videos", |folder| {
            let names: Vec<_> = (0..2).filter_map(|_| free_file(folder, "a").ok()).collect();
            assert_eq!(names, ["a.mp4", "a (2).mp4"].map(|name| folder.join(name)));
        });
    }

    #[test]
    fn a_recording_moves_with_its_sounds() {
        in_folder("recordings", |folder| {
            let source = folder.join(UNFINISHED).join("a");
            let written = fs::create_dir_all(&source)
                .and_then(|()| fs::create_dir(folder.join("a")))
                .and_then(|()| fs::write(source.join("a.mp4"), "video"))
                .and_then(|()| fs::write(source.join("a microphone.m4a"), "voice"));
            assert!(written.is_ok());
            assert_eq!(own_folder(&source.join("a.mp4")), Some(source.as_path()));
            assert_eq!(own_folder(&folder.join(UNFINISHED).join("b.mp4")), None);
            let kept = move_folder(&source, folder).unwrap_or_default();
            assert_eq!(kept, folder.join("a (2)"));
            assert_eq!(main_file(&kept), Some(kept.join("a.mp4")));
            assert!(kept.join("a microphone.m4a").exists());
        });
    }
}
