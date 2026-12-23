use std::fs::{OpenOptions, self};
use std::io::{ErrorKind, Write, self};
use std::path::PathBuf;
use yncorkit_platform::file::FoundFile;
use yncorkit_platform::screen::Capture;
use yncorkit_platform::time::now;
use yncorkit_platform::{folders, recycle_bin};

const LIMIT: u32 = 100;

#[derive(Clone)]
pub struct Screenshot {
    pub path: PathBuf,
    pub name: String,
    pub size: u64,
}

pub fn screenshots_folder() -> io::Result<PathBuf> {
    let folder = folders::app_data().map_err(io::Error::other)?.join("screenshots");
    fs::create_dir_all(&folder)?;
    Ok(folder)
}

pub fn save_screenshot(png: &[u8]) -> io::Result<()> {
    let folder = screenshots_folder()?;
    let time = now();
    let clock = format!("{:02}-{:02}-{:02}", time.hour, time.minute, time.second);
    let name = format!("{} {clock}", time.date());
    for number in 1..=LIMIT {
        let suffix = if number == 1 { String::new() } else { format!(" ({number})") };
        let path = folder.join(format!("{name}{suffix}.png"));
        match OpenOptions::new().write(true).create_new(true).open(path) {
            Ok(mut file) => return file.write_all(png),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    Err(ErrorKind::AlreadyExists.into())
}

pub fn screenshots() -> io::Result<Vec<Screenshot>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(screenshots_folder()?)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().is_some_and(|extension| extension == "png") {
            let name = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            let size = entry.metadata().map_or(0, |details| details.len());
            found.push(Screenshot { path, name, size });
        }
    }
    found.sort_by(|first, second| second.name.cmp(&first.name));
    Ok(found)
}

pub fn remove_screenshot(shot: &Screenshot) -> io::Result<()> {
    let details = fs::metadata(&shot.path)?;
    let file = FoundFile {
        path: shot.path.clone(),
        size: details.len(),
        modified: details.modified()?,
    };
    match recycle_bin::send(&file, &screenshots_folder()?) {
        Ok(_) => Ok(()),
        Err(reason) => Err(io::Error::other(format!("{reason:?}"))),
    }
}

pub fn encode(capture: &Capture) -> io::Result<Vec<u8>> {
    let mut content = Vec::new();
    let mut encoder = png::Encoder::new(&mut content, capture.width, capture.height);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    let colors: Vec<u8> = capture
        .pixels
        .chunks_exact(4)
        .flat_map(|pixel| [pixel[2], pixel[1], pixel[0]])
        .collect();
    let mut writer = encoder.write_header().map_err(io::Error::other)?;
    writer.write_image_data(&colors).map_err(io::Error::other)?;
    writer.finish().map_err(io::Error::other)?;
    Ok(content)
}
