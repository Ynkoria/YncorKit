use std::fs::File;
use std::io::{BufReader, self};
use std::path::Path;
use super::encode;
use yncorkit_platform::screen::Capture;

const MAX_SIDE: u32 = 16_384;

pub fn thumbnail(path: &Path, width: u32, height: u32) -> io::Result<Vec<u8>> {
    encode(&shrink(&decode(path)?, width, height))
}

fn decode(path: &Path) -> io::Result<Capture> {
    let mut decoder = png::Decoder::new(BufReader::new(File::open(path)?));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(io::Error::other)?;
    let (width, height) = reader.info().size();
    let length = reader.output_buffer_size().filter(|_| width.max(height) <= MAX_SIDE);
    let mut colors = vec![0; length.ok_or(io::ErrorKind::FileTooLarge)?];
    let frame = reader.next_frame(&mut colors).map_err(io::Error::other)?;
    let count = frame.color_type.samples();
    let pixels = colors[..frame.buffer_size()]
        .chunks_exact(count)
        .flat_map(|color| match color {
            [red, green, blue, ..] => [*blue, *green, *red, 255],
            [gray, ..] => [*gray, *gray, *gray, 255],
            [] => [0; 4],
        })
        .collect();
    Ok(Capture { width, height, pixels })
}

fn shrink(capture: &Capture, width: u32, height: u32) -> Capture {
    let step = (capture.width.div_ceil(width)).max(capture.height.div_ceil(height)).max(1);
    let (small_width, small_height) =
        ((capture.width / step).max(1), (capture.height / step).max(1));
    let mut pixels = Vec::with_capacity((small_width * small_height * 4) as usize);
    for y in 0..small_height {
        for x in 0..small_width {
            pixels.extend(average(capture, x * step, y * step, step));
        }
    }
    Capture { width: small_width, height: small_height, pixels }
}

fn average(capture: &Capture, left: u32, top: u32, side: u32) -> [u8; 4] {
    let mut total = [0u32; 4];
    let mut count = 0;
    for y in top..(top + side).min(capture.height) {
        for x in left..(left + side).min(capture.width) {
            let start = (y as usize * capture.width as usize + x as usize) * 4;
            if let Some(pixel) = capture.pixels.get(start..start + 4) {
                for (sum, value) in total.iter_mut().zip(pixel) {
                    *sum += u32::from(*value);
                }
                count += 1;
            }
        }
    }
    total.map(|sum| (sum / count.max(1)) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_picture_becomes_small() {
        let pixels = [10, 20, 30, 255].repeat(800 * 300);
        let picture = Capture { width: 800, height: 300, pixels };
        let path = std::env::temp_dir().join(format!("yncorkit-{}.png", std::process::id()));
        let saved = encode(&picture).and_then(|png| std::fs::write(&path, png));
        assert!(saved.is_ok());
        let small = decode(&path).map(|picture| shrink(&picture, 200, 200));
        assert!(thumbnail(&path, 200, 200).is_ok_and(|png| png.len() < 5000));
        let _ = std::fs::remove_file(&path);
        let small = small.map(|small| (small.width, small.height, small.pixels[..4].to_vec()));
        assert_eq!(small.ok(), Some((200, 75, vec![10, 20, 30, 255])));
    }
}
