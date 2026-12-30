use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

pub fn copy_start(from: &Path, to: &Path, length: u64) -> io::Result<()> {
    io::copy(&mut File::open(from)?.take(length), &mut File::create(to)?).map(|_| ())
}

pub fn readable_length(path: &Path) -> io::Result<u64> {
    measure(&mut File::open(path)?)
}

fn measure(source: &mut (impl Read + Seek)) -> io::Result<u64> {
    let end = source.seek(SeekFrom::End(0))?;
    let (mut place, mut readable) = (0, 0);
    while let Some((kind, size)) = next_box(source, place, end)? {
        place += size;
        if &kind != b"moof" {
            readable = place;
        }
    }
    Ok(readable)
}

fn next_box(
    source: &mut (impl Read + Seek),
    place: u64,
    end: u64,
) -> io::Result<Option<([u8; 4], u64)>> {
    if end - place < 16 {
        return Ok(None);
    }
    let (mut short, mut kind, mut long) = ([0; 4], [0; 4], [0; 8]);
    source.seek(SeekFrom::Start(place))?;
    source.read_exact(&mut short)?;
    source.read_exact(&mut kind)?;
    source.read_exact(&mut long)?;
    let size = match u32::from_be_bytes(short) {
        1 => u64::from_be_bytes(long),
        size => u64::from(size),
    };
    let is_whole = size >= 8 && size <= end - place && kind.iter().all(u8::is_ascii_alphanumeric);
    Ok(is_whole.then_some((kind, size)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn part(kind: &[u8; 4], size: u32) -> Vec<u8> {
        let mut part = [&size.to_be_bytes()[..], kind].concat();
        part.resize(size as usize, 5);
        part
    }

    fn readable(parts: &[Vec<u8>]) -> Option<u64> {
        measure(&mut Cursor::new(parts.concat())).ok()
    }

    #[test]
    fn a_broken_end_is_left_out() {
        let good = [part(b"ftyp", 24), part(b"moov", 40), part(b"moof", 32), part(b"mdat", 64)];
        assert_eq!(readable(&good), Some(160));
        for tail in [vec![0; 90], vec![0xa7; 90], part(b"moof", 32), part(b"mdat", 64)[..40].into()] {
            assert_eq!(readable(&[good.concat(), tail]), Some(160));
        }
    }
}
