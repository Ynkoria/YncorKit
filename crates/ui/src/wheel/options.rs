use std::ops::RangeInclusive;
use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use super::cover::ruler::measure::{RulerMode, RulerUnit};
use super::media_pin::MediaPin;
use super::{Mode, Tool};
use yncorkit_calculator::Angle;
use yncorkit_colors::Color;
use yncorkit_platform::shortcut::{Shortcut, Trigger};
use yncorkit_recorder::{AppLevel, CAMERA_SIZES, CameraOrder, Corner, Order};
use yncorkit_video::{Area, Codec, Level, Quality, RATES};

const NORMAL_RATE: u32 = 60;
const NORMAL_KEY: Shortcut =
    Shortcut { control: true, alt: true, shift: false, trigger: Trigger::Key(b'R') };
const NORMAL_REPLAY_KEY: Shortcut =
    Shortcut { control: true, alt: true, shift: false, trigger: Trigger::Key(b'S') };
const NORMAL_PAUSE_KEY: Shortcut =
    Shortcut { control: true, alt: true, shift: false, trigger: Trigger::Key(b'P') };

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColorFormat {
    #[default]
    Hex,
    Rgb,
    Hsl,
}

impl ColorFormat {
    pub fn write(self, color: Color) -> String {
        match self {
            Self::Hex => color.hex(),
            Self::Rgb => color.rgb_text(),
            Self::Hsl => color.hsl_text(),
        }
    }
}

pub const COUNTDOWNS: [u32; 3] = [0, 3, 5];
pub const REPLAY_LENGTHS: [u32; 4] = [15, 30, 60, 120];

pub const BITRATES: RangeInclusive<u32> = 2..=100;

const MEGABIT: u32 = 1_000_000;
const SOUND_BYTES: u64 = 16_000;
const NORMAL_REPLAY: u32 = 30;
const NORMAL_CAMERA_SIZE: u32 = 22;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    #[default]
    Screen,
    Window,
    Area,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VideoOptions {
    pub level: Level,
    pub rate: u32,
    pub quality: Quality,
    pub bitrate: Option<u32>,
    pub sound: bool,
    pub only_app: bool,
    pub mixer: bool,
    pub app_levels: Vec<AppLevel>,
    pub microphone: bool,
    pub pointer: bool,
    pub shortcut: bool,
    pub key: String,
    pub pause_key: String,
    pub codec: Option<Codec>,
    pub target: Target,
    pub window_app: Option<String>,
    pub computer_volume: u32,
    pub microphone_volume: u32,
    pub microphone_device: Option<String>,
    pub countdown: u32,
    pub opens_folder: bool,
    pub shows_bar: bool,
    pub clicks: bool,
    pub camera: bool,
    pub camera_device: Option<String>,
    pub camera_corner: Corner,
    pub camera_size: u32,
    pub replay_seconds: u32,
    pub replay_key: String,
}

impl Default for VideoOptions {
    fn default() -> Self {
        Self {
            level: Level::P1080,
            rate: NORMAL_RATE,
            quality: Quality::Balanced,
            bitrate: None,
            sound: true,
            only_app: false,
            mixer: false,
            app_levels: Vec::new(),
            microphone: false,
            pointer: true,
            shortcut: true,
            key: NORMAL_KEY.text(),
            pause_key: NORMAL_PAUSE_KEY.text(),
            codec: None,
            target: Target::Screen,
            window_app: None,
            computer_volume: 100,
            microphone_volume: 100,
            microphone_device: None,
            countdown: 0,
            opens_folder: false,
            shows_bar: true,
            clicks: false,
            camera: false,
            camera_device: None,
            camera_corner: Corner::default(),
            camera_size: NORMAL_CAMERA_SIZE,
            replay_seconds: NORMAL_REPLAY,
            replay_key: NORMAL_REPLAY_KEY.text(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preset {
    Small,
    Balanced,
    High,
    Smooth,
}

impl Preset {
    pub const ALL: [Self; 4] = [Self::Small, Self::Balanced, Self::High, Self::Smooth];

    pub fn name(self) -> &'static str {
        match self {
            Self::Small => "small",
            Self::Balanced => "balanced",
            Self::High => "high",
            Self::Smooth => "smooth",
        }
    }

    pub fn picture(self) -> (Level, u32) {
        match self {
            Self::Small => (Level::P720, 30),
            Self::Balanced | Self::High => (Level::P1080, 60),
            Self::Smooth => (Level::P1080, 120),
        }
    }

    fn quality(self) -> Quality {
        match self {
            Self::Small => Quality::Small,
            Self::Balanced => Quality::Balanced,
            Self::High | Self::Smooth => Quality::High,
        }
    }
}

impl VideoOptions {
    pub fn use_preset(&mut self, preset: Preset) {
        (self.level, self.rate) = preset.picture();
        (self.quality, self.bitrate) = (preset.quality(), None);
    }

    pub fn preset(&self) -> Option<Preset> {
        let is_used = |preset: &Preset| {
            preset.picture() == (self.level, self.rate()) && preset.quality() == self.quality
        };
        Preset::ALL.into_iter().find(is_used).filter(|_| self.bitrate.is_none())
    }

    pub fn rate(&self) -> u32 {
        if RATES.contains(&self.rate) { self.rate } else { NORMAL_RATE }
    }

    pub fn bitrate(&self) -> Option<u32> {
        self.bitrate.map(|bitrate| bitrate.clamp(*BITRATES.start(), *BITRATES.end()))
    }

    pub fn fitting_bitrate(&self) -> u32 {
        let calm = match self.level {
            Level::P480 => 4,
            Level::P720 => 8,
            Level::P1080 => 14,
            Level::P1440 => 24,
        };
        match self.rate() {
            120 => calm * 5 / 2,
            60 => calm * 3 / 2,
            _ => calm,
        }
    }

    pub fn minute_size(&self) -> Option<u64> {
        let sources = u64::from(self.sound) + u64::from(self.microphone);
        let files = sources + sources.min(1);
        let picture = u64::from(self.bitrate()? * MEGABIT) / 8;
        Some((picture + files * SOUND_BYTES) * 60)
    }

    pub fn key(&self) -> Shortcut {
        written_key(&self.key).unwrap_or(NORMAL_KEY)
    }

    pub fn pause_key(&self) -> Shortcut {
        written_key(&self.pause_key).unwrap_or(NORMAL_PAUSE_KEY)
    }

    pub fn replay_key(&self) -> Shortcut {
        written_key(&self.replay_key).unwrap_or(NORMAL_REPLAY_KEY)
    }

    pub fn replay_seconds(&self) -> u32 {
        if REPLAY_LENGTHS.contains(&self.replay_seconds) { self.replay_seconds } else { NORMAL_REPLAY }
    }

    pub fn camera_size(&self) -> u32 {
        if CAMERA_SIZES.contains(&self.camera_size) { self.camera_size } else { NORMAL_CAMERA_SIZE }
    }

    pub fn camera_order(&self) -> Option<CameraOrder> {
        self.camera.then(|| CameraOrder {
            device: self.camera_device.clone(),
            corner: self.camera_corner,
            size: self.camera_size(),
        })
    }

    pub fn order(&self, path: PathBuf, area: Area, app: Option<u32>) -> Order {
        Order {
            path,
            area,
            window: None,
            level: self.level,
            rate: self.rate(),
            quality: self.quality,
            bits: self.bitrate().map(|bitrate| bitrate * MEGABIT),
            codec: self.codec,
            sound: self.sound,
            app,
            apps: self.mixer.then(|| self.app_levels.clone()),
            microphone: self.microphone,
            microphone_device: self.microphone_device.clone(),
            computer_volume: self.computer_volume,
            microphone_volume: self.microphone_volume,
            pointer: self.pointer,
            clicks: self.clicks,
            camera: self.camera_order(),
        }
    }

    pub fn app_level(&self, name: &str) -> AppLevel {
        let known = self.app_levels.iter().find(|level| level.name == name);
        known.cloned().unwrap_or_else(|| AppLevel { name: name.to_owned(), is_on: true, volume: 100 })
    }

    pub fn countdown(&self) -> u32 {
        if COUNTDOWNS.contains(&self.countdown) { self.countdown } else { 0 }
    }
}

fn written_key(text: &str) -> Option<Shortcut> {
    Shortcut::parse(text).filter(|key| matches!(key.trigger, Trigger::Key(_)))
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ToolOptions {
    pub in_app: Vec<Tool>,
    pub rescan: bool,
    pub note_stays: bool,
    pub note_kept: bool,
    pub calculator_full: bool,
    pub calculator_copies: bool,
    pub calculator_radians: bool,
    pub calculator_start: Mode,
    pub currency_from: String,
    pub currency_to: String,
    pub color_format: ColorFormat,
    pub color_strip: bool,
    pub color_panel: bool,
    pub screenshot_saves: bool,
    pub screenshot_copies: bool,
    pub ruler_straight: bool,
    pub ruler_mode: RulerMode,
    pub ruler_unit: RulerUnit,
    pub ruler_low: bool,
    pub sound_step: u32,
    pub system_seconds: u64,
    pub clipboard_history: bool,
    pub stopwatch_seconds: bool,
    pub converter_start: String,
    pub media_playing: bool,
    pub media_pin: MediaPin,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_pin_at: Option<[i32; 2]>,
    pub brightness_step: u32,
    pub video: VideoOptions,
}

impl Default for ToolOptions {
    fn default() -> Self {
        Self {
            in_app: Vec::new(),
            rescan: true,
            note_stays: false,
            note_kept: false,
            calculator_full: false,
            calculator_copies: true,
            calculator_radians: false,
            calculator_start: Mode::Normal,
            currency_from: "USD".to_owned(),
            currency_to: "TRY".to_owned(),
            color_format: ColorFormat::Hex,
            color_strip: true,
            color_panel: false,
            screenshot_saves: true,
            screenshot_copies: true,
            ruler_straight: false,
            ruler_mode: RulerMode::Auto,
            ruler_unit: RulerUnit::Pixels,
            ruler_low: false,
            sound_step: 5,
            system_seconds: 1,
            clipboard_history: false,
            stopwatch_seconds: false,
            converter_start: "length".to_owned(),
            media_playing: false,
            media_pin: MediaPin::Off,
            media_pin_at: None,
            brightness_step: 5,
            video: VideoOptions::default(),
        }
    }
}

impl ToolOptions {
    pub fn angle(&self) -> Angle {
        if self.calculator_radians { Angle::Radians } else { Angle::Degrees }
    }
}

#[cfg(test)]
mod tests {
    use super::{Level, Preset, VideoOptions};

    #[test]
    fn a_preset_is_recognised_until_something_else_is_chosen() {
        let mut options = VideoOptions::default();
        assert_eq!(options.preset(), Some(Preset::Balanced));
        for preset in Preset::ALL {
            options.use_preset(preset);
            assert_eq!(options.preset(), Some(preset));
        }
        options.bitrate = Some(20);
        assert_eq!(options.preset(), None);
        options.use_preset(Preset::High);
        assert_eq!((options.preset(), options.bitrate), (Some(Preset::High), None));
    }

    #[test]
    fn a_minute_is_counted_from_the_bitrate_and_the_sounds() {
        let mut options = VideoOptions { sound: false, ..VideoOptions::default() };
        assert_eq!(options.minute_size(), None);
        options.bitrate = Some(20);
        assert_eq!(options.minute_size(), Some(150_000_000));
        options.sound = true;
        assert_eq!(options.minute_size(), Some(151_920_000));
    }

    #[test]
    fn a_written_bitrate_stays_in_its_range() {
        let written = |bitrate| VideoOptions { bitrate, ..VideoOptions::default() }.bitrate();
        assert_eq!([None, Some(0), Some(24), Some(9000)].map(written), [None, Some(2), Some(24), Some(100)]);
        let options = VideoOptions { level: Level::P1080, rate: 60, ..VideoOptions::default() };
        assert_eq!(options.fitting_bitrate(), 21);
        let options = VideoOptions { level: Level::P1440, rate: 120, ..options };
        assert_eq!(options.fitting_bitrate(), 60);
    }
}
