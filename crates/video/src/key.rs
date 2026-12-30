use crate::reader::{Shot, bytes_of};
use crate::{Codec, Result};
use windows::Win32::Media::MediaFoundation::MFSampleExtension_CleanPoint;

const AV1_HEAD: u8 = 1;
const AV1_FRAMES: [u8; 2] = [3, 6];
const H264_KEY: u8 = 5;
const H264_HEADS: [u8; 2] = [7, 8];
const HEVC_KEYS: [u8; 2] = [19, 20];
const HEVC_HEADS: [u8; 3] = [32, 33, 34];

type Unit<'a> = (u8, &'a [u8]);

impl Shot {
    pub fn is_key(&self, codec: Codec) -> Result<bool> {
        Ok(self.is_marked() && bytes_of(&self.sample, |packed| is_key(codec, packed))?)
    }

    pub fn heads(&self, codec: Codec) -> Result<Vec<Vec<u8>>> {
        bytes_of(&self.sample, |packed| heads(codec, packed))
    }

    pub fn size(&self) -> Result<u64> {
        unsafe { self.sample.GetTotalLength() }.map(u64::from)
    }

    pub fn leave_out_false_key(&self, codec: Codec) -> Result<()> {
        if self.is_marked() && !self.is_key(codec)? {
            unsafe { self.sample.SetUINT32(&MFSampleExtension_CleanPoint, 0) }?;
        }
        Ok(())
    }

    fn is_marked(&self) -> bool {
        unsafe { self.sample.GetUINT32(&MFSampleExtension_CleanPoint) }.unwrap_or(0) != 0
    }
}

fn is_key(codec: Codec, packed: &[u8]) -> bool {
    let units = units(codec, packed);
    match codec {
        Codec::H264 => units.iter().any(|unit| unit.0 == H264_KEY),
        Codec::Hevc => units.iter().any(|unit| HEVC_KEYS.contains(&unit.0)),
        Codec::Av1 => {
            let frame = units.iter().find(|unit| AV1_FRAMES.contains(&unit.0));
            frame.is_some_and(|(_, content)| content.first().is_some_and(|start| start >> 5 == 0))
        }
    }
}

fn heads(codec: Codec, packed: &[u8]) -> Vec<Vec<u8>> {
    let is_head = |kind: u8| match codec {
        Codec::H264 => H264_HEADS.contains(&kind),
        Codec::Hevc => HEVC_HEADS.contains(&kind),
        Codec::Av1 => kind == AV1_HEAD,
    };
    let units = units(codec, packed).into_iter().filter(|unit| is_head(unit.0));
    let mut heads: Vec<_> = units.map(|unit| unit.1.to_vec()).collect();
    heads.sort();
    heads.dedup();
    heads
}

fn units(codec: Codec, packed: &[u8]) -> Vec<Unit<'_>> {
    match codec {
        Codec::Av1 => sized_units(packed),
        Codec::H264 => marked_units(packed, |start| start & 31),
        Codec::Hevc => marked_units(packed, |start| start >> 1 & 63),
    }
}

fn marked_units(packed: &[u8], kind: impl Fn(u8) -> u8) -> Vec<Unit<'_>> {
    let marks = packed.windows(3).enumerate().filter(|(_, part)| *part == [0, 0, 1]);
    let starts: Vec<_> = marks.map(|(place, _)| place + 3).collect();
    let ends = starts.iter().skip(1).map(|start| start - 3).chain([packed.len()]);
    let content = starts.iter().zip(ends).filter_map(|(start, end)| packed.get(*start..end));
    content.filter_map(|unit| Some((kind(*unit.first()?), without_zeros(unit)))).collect()
}

fn without_zeros(unit: &[u8]) -> &[u8] {
    let end = unit.iter().rposition(|byte| *byte != 0).map_or(0, |last| last + 1);
    &unit[..end]
}

fn sized_units(mut packed: &[u8]) -> Vec<Unit<'_>> {
    let mut units = Vec::new();
    while let Some((unit, rest)) = first_sized(packed) {
        units.push(unit);
        packed = rest;
    }
    units
}

fn first_sized(packed: &[u8]) -> Option<(Unit<'_>, &[u8])> {
    let head = packed.first()?;
    let start = 1 + usize::from(head >> 2 & 1);
    let content = packed.get(start..)?;
    let (size, length) = if head >> 1 & 1 == 1 { size_at(content)? } else { (content.len(), 0) };
    let content = content.get(length..)?;
    let (unit, rest) = content.split_at_checked(size)?;
    Some(((head >> 3 & 15, unit), rest))
}

fn size_at(bytes: &[u8]) -> Option<(usize, usize)> {
    let mut size = 0;
    for (number, byte) in bytes.iter().take(5).enumerate() {
        size |= usize::from(byte & 127) << (7 * number);
        if byte & 128 == 0 {
            return Some((size, number + 1));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_whole_av1_picture_is_a_key() {
        let head = [10, 3, 0, 0, 9];
        let with = |frame: &[u8]| [&[18, 0], &head[..], frame].concat();
        assert!(is_key(Codec::Av1, &with(&[50, 2, 16, 0])));
        assert!(!is_key(Codec::Av1, &with(&[50, 2, 48, 0])));
        assert!(!is_key(Codec::Av1, &with(&[])));
        assert_eq!(heads(Codec::Av1, &with(&[50, 2, 16, 0])), [[0, 0, 9]]);
    }

    #[test]
    fn a_repeated_head_is_no_h264_key() {
        let head = [0, 0, 0, 1, 9, 48, 0, 0, 1, 103, 100];
        assert!(is_key(Codec::H264, &[&head[..], &[0, 0, 1, 101, 7]].concat()));
        let changed = [&head[..], &[0, 0, 0, 1, 97, 7]].concat();
        assert!(!is_key(Codec::H264, &changed));
        assert_eq!(heads(Codec::H264, &changed), [[103, 100]]);
    }

    #[test]
    fn an_hevc_key_is_known_by_its_kind() {
        assert!(is_key(Codec::Hevc, &[0, 0, 1, 64, 1, 0, 0, 1, 38, 1]));
        assert!(!is_key(Codec::Hevc, &[0, 0, 1, 64, 1, 0, 0, 1, 2, 1]));
    }
}
