use std::thread::sleep;
use std::time::Duration;
use yncorkit_recorder::{Order, Recorder};
use yncorkit_video::{Area, Codec, Level, Quality};

fn main() -> yncorkit_video::Result<()> {
    let values: Vec<String> = std::env::args().skip(1).collect();
    let number = |place: usize, usual: u32| {
        values.get(place).and_then(|value| value.parse().ok()).unwrap_or(usual)
    };
    let path = std::env::temp_dir().join("yncorkit-record.mp4");
    let [width, height, rate, seconds] =
        [number(0, 1920), number(1, 1080), number(2, 60), number(3, 3)];
    let codec = Codec::ALL.get(number(4, 0) as usize).copied();
    let recorder = Recorder::start(Order {
        path: path.clone(),
        area: Area { left: 0, top: 0, width, height },
        window: None,
        level: Level::P1080,
        rate,
        quality: Quality::Balanced,
        bits: None,
        codec,
        sound: true,
        app: None,
        apps: None,
        microphone: false,
        microphone_device: None,
        computer_volume: 100,
        microphone_volume: 100,
        pointer: true,
        clicks: true,
        camera: None,
    })?;
    sleep(Duration::from_secs(seconds.into()));
    let (codec, skipped, position) = (recorder.codec, recorder.skipped(), recorder.position());
    let state = recorder.stop();
    let size = std::fs::metadata(&path).map_or(0, |details| details.len() / 1024);
    println!("{state:?} {codec:?} {position:?} skipped {skipped} size {size} KB");
    Ok(())
}
