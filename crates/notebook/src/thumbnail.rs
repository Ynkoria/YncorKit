use std::io;
use std::path::Path;
use yncorkit_picture::Rows;
use yncorkit_platform::screen::Capture;

const COLORS: usize = 3;
const MAX_SIDE: u32 = 16_384;

pub fn thumbnail(path: &Path, width: u32, height: u32) -> io::Result<Capture> {
    let rows = Rows::open(path).map_err(io::Error::other)?;
    if rows.width.max(rows.height) > MAX_SIDE {
        return Err(io::ErrorKind::FileTooLarge.into());
    }
    let mut small = Small::new((rows.width, rows.height), (width, height));
    rows.each(|row| small.add(row)).map_err(io::Error::other)?;
    Ok(small.finish())
}

struct Small {
    step: usize,
    size: (usize, usize),
    rows: usize,
    sums: Vec<[u32; 3]>,
    pixels: Vec<u8>,
}

impl Small {
    fn new((width, height): (u32, u32), room: (u32, u32)) -> Self {
        let step = width.div_ceil(room.0).max(height.div_ceil(room.1)).max(1);
        let size = ((width / step).max(1) as usize, (height / step).max(1) as usize);
        Self {
            step: step as usize,
            size,
            rows: 0,
            sums: vec![[0; 3]; size.0],
            pixels: Vec::with_capacity(size.0 * size.1 * 4),
        }
    }

    fn add(&mut self, row: &[u8]) {
        if self.pixels.len() == self.size.0 * self.size.1 * 4 {
            return;
        }
        for (sum, block) in self.sums.iter_mut().zip(row.chunks(self.step * COLORS)) {
            for color in block.chunks_exact(COLORS) {
                for (sum, part) in sum.iter_mut().zip(color) {
                    *sum += u32::from(*part);
                }
            }
        }
        self.rows += 1;
        if self.rows == self.step {
            self.write();
        }
    }

    fn write(&mut self) {
        let area = (self.rows * self.step) as u32;
        for sum in &mut self.sums {
            let [blue, green, red] = sum.map(|sum| (sum / area) as u8);
            self.pixels.extend([blue, green, red, 255]);
            *sum = [0; 3];
        }
        self.rows = 0;
    }

    fn finish(mut self) -> Capture {
        if self.rows > 0 && self.pixels.is_empty() {
            self.write();
        }
        let (width, height) = self.size;
        self.pixels.resize(width * height * 4, 0);
        Capture { width: width as u32, height: height as u32, pixels: self.pixels }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encode;

    #[test]
    fn a_saved_picture_becomes_small() {
        let pixels = [10, 20, 30, 255].repeat(800 * 300);
        let picture = Capture { width: 800, height: 300, pixels };
        let path = std::env::temp_dir().join(format!("yncorkit-{}.png", std::process::id()));
        let saved = encode(&picture).and_then(|png| std::fs::write(&path, png));
        assert!(saved.is_ok());
        let small = thumbnail(&path, 200, 200);
        let _ = std::fs::remove_file(&path);
        let small = small.map(|small| (small.width, small.height, small.pixels[..4].to_vec()));
        assert_eq!(small.ok(), Some((200, 75, vec![10, 20, 30, 255])));
    }
}
