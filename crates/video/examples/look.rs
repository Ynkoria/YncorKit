use std::io::Write;
use std::path::Path;
use std::time::{Duration, Instant};

fn main() -> yncorkit_video::Result<()> {
    let values: Vec<String> = std::env::args().skip(1).collect();
    let [path, target, time, width] = [0, 1, 2, 3].map(|place| values.get(place).cloned());
    let path = path.unwrap_or_default();
    let path = Path::new(&path);
    println!("{:?}", yncorkit_video::details(path)?);
    let time = time.and_then(|time| time.parse().ok()).unwrap_or(0.);
    let width = width.and_then(|width| width.parse().ok()).unwrap_or(960);
    let start = Instant::now();
    let picture =
        yncorkit_video::picture_at(path, Duration::from_secs_f64(time), (width, width))?;
    println!("{} x {} in {:?}", picture.width, picture.height, start.elapsed());
    if let Some(target) = target {
        let mut file = std::fs::File::create(target)?;
        file.write_all(&picture.width.to_le_bytes())?;
        file.write_all(&picture.pixels)?;
    }
    let start = Instant::now();
    let mut count = 0;
    yncorkit_video::strip(path, 12, (160, 90), |_, _| {
        count += 1;
        true
    })?;
    println!("strip of {count} in {:?}", start.elapsed());
    Ok(())
}
