use crate::Codec;
use serde::{Deserialize, Serialize};

pub const RATES: [u32; 3] = [30, 60, 120];

const SMALLEST: (u32, u32) = (256, 144);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    P480,
    P720,
    #[default]
    P1080,
    P1440,
}

impl Level {
    pub const ALL: [Self; 4] = [Self::P480, Self::P720, Self::P1080, Self::P1440];

    pub fn name(self) -> &'static str {
        match self {
            Self::P480 => "480p",
            Self::P720 => "720p",
            Self::P1080 => "1080p",
            Self::P1440 => "2K",
        }
    }

    pub fn keeping(width: u32, height: u32) -> Self {
        let largest = fit(width, height, Self::P1440);
        let keeps = |level: &Self| fit(width, height, *level) == largest;
        Self::ALL.into_iter().find(keeps).unwrap_or(Self::P1440)
    }

    pub fn is_filled_by(self, width: u32, height: u32) -> bool {
        let (long, short) = self.room();
        width.max(height) >= long || width.min(height) >= short
    }

    fn room(self) -> (u32, u32) {
        match self {
            Self::P480 => (854, 480),
            Self::P720 => (1280, 720),
            Self::P1080 => (1920, 1080),
            Self::P1440 => (2560, 1440),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Quality {
    Small,
    #[default]
    Balanced,
    High,
}

impl Quality {
    pub const ALL: [Self; 3] = [Self::Small, Self::Balanced, Self::High];

    pub fn name(self) -> &'static str {
        match self {
            Self::Small => "small",
            Self::Balanced => "balanced",
            Self::High => "high",
        }
    }

    pub(crate) fn coarseness(self, codec: Codec) -> u64 {
        match (codec, self) {
            (Codec::Av1, Self::Small) => 36,
            (Codec::Av1, Self::Balanced) => 30,
            (Codec::Av1, Self::High) => 24,
            (Codec::Hevc, Self::Small) => 32,
            (Codec::Hevc, Self::Balanced) => 27,
            (Codec::Hevc, Self::High) => 22,
            (Codec::H264, Self::Small) => 28,
            (Codec::H264, Self::Balanced) => 22,
            (Codec::H264, Self::High) => 18,
        }
    }

    pub(crate) fn sound_bytes(self) -> u32 {
        match self {
            Self::Small => 12_000,
            Self::Balanced => 16_000,
            Self::High => 24_000,
        }
    }
}

pub fn fit(width: u32, height: u32, level: Level) -> (u32, u32) {
    let is_tall = height > width;
    let turn = |(long, short)| if is_tall { (short, long) } else { (long, short) };
    let (room, least) = (turn(level.room()), turn(SMALLEST));
    let scale = |side: (u32, u32)| {
        let across = f64::from(side.0) / f64::from(width.max(1));
        let down = f64::from(side.1) / f64::from(height.max(1));
        (across, down)
    };
    let (most, few) = (scale(room), scale(least));
    let factor = 1f64.max(few.0.max(few.1)).min(most.0.min(most.1));
    let even = |side: u32, least: u32, most: u32| {
        let side = (f64::from(side) * factor / 2.).round() as u32 * 2;
        side.clamp(least.min(most), most)
    };
    (even(width, least.0, room.0), even(height, least.1, room.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_video_never_gets_larger_than_its_level() {
        assert_eq!(fit(1920, 1080, Level::P1080), (1920, 1080));
        assert_eq!(fit(3840, 2160, Level::P1080), (1920, 1080));
        assert_eq!(fit(1920, 1080, Level::P480), (854, 480));
        assert_eq!(fit(1080, 1920, Level::P720), (720, 1280));
        assert_eq!(fit(3440, 1440, Level::P1080), (1920, 804));
        assert_eq!(fit(641, 401, Level::P1080), (642, 402));
    }

    #[test]
    fn a_large_level_does_not_stretch_a_small_screen() {
        assert_eq!(fit(2560, 1440, Level::P1440), (2560, 1440));
        assert_eq!(fit(3840, 2160, Level::P1440), (2560, 1440));
        assert_eq!(fit(1440, 2560, Level::P1440), (1440, 2560));
        assert_eq!(fit(1920, 1080, Level::P1440), (1920, 1080));
        assert!(!Level::P1440.is_filled_by(1920, 1080));
        assert!(!Level::P1440.is_filled_by(1200, 1920));
        assert!(Level::P1440.is_filled_by(1440, 2560));
        assert!(Level::P1440.is_filled_by(3440, 1440));
    }

    #[test]
    fn the_smallest_level_that_keeps_every_pixel_is_found() {
        assert_eq!(Level::keeping(1280, 720), Level::P720);
        assert_eq!(Level::keeping(1920, 1080), Level::P1080);
        assert_eq!(Level::keeping(2560, 1440), Level::P1440);
        assert_eq!(Level::keeping(3840, 2160), Level::P1440);
    }

    #[test]
    fn small_areas_grow_to_what_encoders_accept() {
        assert_eq!(fit(128, 72, Level::P1080), (256, 144));
        let (width, height) = fit(1000, 20, Level::P1080);
        assert!(width <= 1920 && height >= 144, "{width} {height}");
    }
}
