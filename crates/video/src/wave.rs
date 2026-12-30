use crate::Result;
use crate::clock::SECOND;
use crate::media::MediaSession;
use crate::reader::{Reader, bytes_of};
use crate::types::sound;
use std::path::Path;

pub const WAVE_PACE: usize = 20;

const PAIR: usize = 4;
const LOUDEST: u32 = 32_768;

pub fn wave(path: &Path) -> Result<Vec<u8>> {
    let _session = MediaSession::open()?;
    let reader = Reader::open(path, None)?;
    reader.read_sound(&sound()?)?;
    let part = crate::types::SOUND_PACE as usize / WAVE_PACE * PAIR;
    let mut levels = Vec::new();
    while let Some(shot) = reader.next_sound()? {
        let mut place = usize::try_from(shot.time * WAVE_PACE as i64 / SECOND).unwrap_or(0);
        bytes_of(&shot.sample, |bytes| {
            for bytes in bytes.chunks(part) {
                raise(&mut levels, place, level(bytes));
                place += 1;
            }
        })?;
    }
    Ok(levels)
}

fn raise(levels: &mut Vec<u8>, place: usize, level: u8) {
    if levels.len() <= place {
        levels.resize(place + 1, 0);
    }
    levels[place] = levels[place].max(level);
}

fn level(bytes: &[u8]) -> u8 {
    let sides = bytes.as_chunks::<2>().0.iter();
    let peak = sides.map(|side| u32::from(i16::from_le_bytes(*side).unsigned_abs())).max();
    (peak.unwrap_or(0) * 255 / LOUDEST) as u8
}

#[cfg(test)]
mod tests {
    use super::{level, raise};

    #[test]
    fn a_level_is_the_loudest_side() {
        let sides = [100i16, -32_768, 5].map(i16::to_le_bytes).concat();
        assert_eq!(level(&sides), 255);
        assert_eq!(level(&[]), 0);
    }

    #[test]
    fn a_place_keeps_its_loudest_level() {
        let mut levels = Vec::new();
        raise(&mut levels, 2, 7);
        raise(&mut levels, 2, 3);
        assert_eq!(levels, [0, 0, 7]);
    }
}
