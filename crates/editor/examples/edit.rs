use std::path::PathBuf;
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};
use yncorkit_editor::{Crop, Film, Player, Wish, export, open};
use yncorkit_video::{Codec, Level, Quality, details};

fn main() -> yncorkit_video::Result<()> {
    let folder = std::env::temp_dir();
    let source = folder.join("yncorkit-record.mp4");
    let mut film = Film::of(open(source)?.0);
    film.split(u64::from(film.rate));
    film.split(2 * u64::from(film.rate));
    film.pieces[1].speed = 200;
    film.pieces.swap(0, 2);
    play(&film)?;
    for (number, crop) in [None, Some(Crop { left: 0.5, top: 0., right: 1., bottom: 1. })]
        .into_iter()
        .enumerate()
    {
        film.crop = crop;
        let path: PathBuf = folder.join(format!("yncorkit-edit-{number}.mp4"));
        let wish = Wish {
            path: path.clone(),
            level: Level::P1080,
            rate: 60,
            quality: Quality::Balanced,
            codec: Some(Codec::ALL[number * 2]),
        };
        let start = Instant::now();
        let done = export(&film, &wish, |_| true)?;
        let spent = start.elapsed();
        println!("{done} in {spent:?}, wanted {:?}: {:?}", film.length(), details(&path)?);
    }
    Ok(())
}

fn play(film: &Film) -> yncorkit_video::Result<()> {
    let (sender, receiver) = channel();
    let player = Player::open((960, 540), move |shown| {
        let _ = shown.map(|shown| sender.send(shown));
    })?;
    player.change(film.clone(), 0);
    let start = Instant::now();
    let first = receiver.recv_timeout(Duration::from_secs(5)).ok();
    println!("first {:?} after {:?}", first.map(|shown| shown.frame), start.elapsed());
    player.play(true);
    let start = Instant::now();
    let (mut pictures, mut last) = (0, 0);
    while let Ok(shown) = receiver.recv_timeout(Duration::from_secs(3)) {
        pictures += usize::from(shown.picture.is_some());
        last = shown.frame;
        if !shown.is_playing && start.elapsed() > Duration::from_millis(500) {
            break;
        }
    }
    println!("{pictures} pictures until {last:?} in {:?}", start.elapsed());
    Ok(())
}
