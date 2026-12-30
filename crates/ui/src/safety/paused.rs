use crate::settings::Settings;
use crate::taskbar::IS_OFFERED;
use crate::wheel::MediaPin;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Risky {
    Taskbar,
    WindowsBar,
    Corners,
    Frame,
    MediaPin,
    Mods,
    Wheel,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Paused {
    pub taskbar: bool,
    pub windows_bar: bool,
    pub corners: bool,
    pub frame: bool,
    pub media_pin: MediaPin,
    pub mods: bool,
    pub wheel: bool,
}

impl Risky {
    pub const ALL: [Self; 7] = [
        Self::Taskbar,
        Self::WindowsBar,
        Self::Corners,
        Self::Frame,
        Self::MediaPin,
        Self::Mods,
        Self::Wheel,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Taskbar => "taskbar",
            Self::WindowsBar => "windows_bar",
            Self::Corners => "corners",
            Self::Frame => "frame",
            Self::MediaPin => "media_pin",
            Self::Mods => "mods",
            Self::Wheel => "wheel",
        }
    }

    pub fn text(self) -> &'static str {
        match self {
            Self::Taskbar => "crash.feature.taskbar",
            Self::WindowsBar => "crash.feature.windows_bar",
            Self::Corners => "crash.feature.corners",
            Self::Frame => "crash.feature.frame",
            Self::MediaPin => "crash.feature.media_pin",
            Self::Mods => "crash.feature.mods",
            Self::Wheel => "settings.wheel",
        }
    }

    pub fn is_offered(self) -> bool {
        IS_OFFERED || !matches!(self, Self::Taskbar | Self::WindowsBar | Self::Corners | Self::Frame)
    }

    pub fn is_on(self, settings: &Settings) -> bool {
        match self {
            Self::Taskbar => settings.taskbar.enabled,
            Self::WindowsBar => settings.taskbar.hides_windows,
            Self::Corners => settings.taskbar.corners.enabled,
            Self::Frame => settings.taskbar.frame.enabled,
            Self::MediaPin => settings.tools.media_pin != MediaPin::Off,
            Self::Mods => settings.developer,
            Self::Wheel => settings.wheel.enabled,
        }
    }
}

impl Paused {
    pub fn has(&self, risky: Risky) -> bool {
        match risky {
            Risky::Taskbar => self.taskbar,
            Risky::WindowsBar => self.windows_bar,
            Risky::Corners => self.corners,
            Risky::Frame => self.frame,
            Risky::MediaPin => self.media_pin != MediaPin::Off,
            Risky::Mods => self.mods,
            Risky::Wheel => self.wheel,
        }
    }
}

impl Paused {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

impl Settings {
    pub fn pause_risky(&mut self, with_wheel: bool) {
        let paused = &mut self.paused;
        paused.taskbar |= std::mem::take(&mut self.taskbar.enabled);
        paused.windows_bar |= std::mem::take(&mut self.taskbar.hides_windows);
        paused.corners |= std::mem::take(&mut self.taskbar.corners.enabled);
        paused.frame |= std::mem::take(&mut self.taskbar.frame.enabled);
        paused.mods |= std::mem::take(&mut self.developer);
        if with_wheel {
            paused.wheel |= std::mem::take(&mut self.wheel.enabled);
        }
        let pin = std::mem::take(&mut self.tools.media_pin);
        if pin != MediaPin::Off {
            paused.media_pin = pin;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_used_features_are_paused_and_nothing_else_changes() {
        let mut settings = Settings { streaming_mode: true, ..Settings::default() };
        (settings.taskbar.enabled, settings.taskbar.corners.enabled) = (true, true);
        settings.tools.media_pin = MediaPin::Screen;
        let pins = settings.taskbar.pins.clone();
        settings.pause_risky(false);
        assert!(settings.wheel.enabled && !settings.paused.has(Risky::Wheel));
        settings.pause_risky(true);
        assert!(Risky::ALL.iter().all(|risky| !risky.is_on(&settings)));
        assert_eq!(settings.waiting().len(), if IS_OFFERED { 4 } else { 2 });
        let paused = Risky::ALL.map(|risky| settings.paused.has(risky));
        assert_eq!(paused, [true, false, true, false, true, false, true]);
        assert_eq!(settings.paused.media_pin, MediaPin::Screen);
        assert!(settings.streaming_mode && settings.taskbar.pins == pins);
    }
}
