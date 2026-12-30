use serde::{Deserialize, Serialize};
use crate::style::{Motion, used_motion};
use super::Opening;
use super::tool::{APP_TOOLS, Tool, WHEEL_TOOLS};
use yncorkit_platform::shortcut::{Shortcut, Trigger};

const DEFAULT_SLICES: [Tool; 8] = [
    Tool::Scan,
    Tool::Speed,
    Tool::Calculator,
    Tool::ColorPicker,
    Tool::Ruler,
    Tool::QuickNote,
    Tool::Tools,
    Tool::Settings,
];
pub const SLICE_COUNTS: [usize; 3] = [4, 6, 8];
pub const SMALLEST: usize = 60;
pub const LARGEST: usize = 200;
pub const SMALLEST_CENTER: usize = 70;
pub const LARGEST_CENTER: usize = 130;
const USUAL: usize = 100;
const USUAL_RADIUS: f32 = 190.;
const FORMER_SIZES: [usize; 5] = [79, 89, 100, 113, 126];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WheelSettings {
    pub enabled: bool,
    pub tray: bool,
    pub mouse: String,
    pub keyboard: String,
    pub slices: Vec<Tool>,
    pub size: usize,
    pub center: usize,
    pub opening: Opening,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub motion: Option<Motion>,
}

impl Default for WheelSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            tray: true,
            mouse: "Alt + Mouse 5".to_owned(),
            keyboard: "Alt + Shift + Space".to_owned(),
            slices: DEFAULT_SLICES.to_vec(),
            size: USUAL,
            center: USUAL,
            opening: Opening::Bloom,
            motion: None,
        }
    }
}

impl WheelSettings {
    pub fn repaired(mut self) -> Self {
        let default = Self::default();
        let mut seen = Vec::new();
        self.slices.retain(|tool| {
            let new = !seen.contains(tool);
            seen.push(*tool);
            new
        });
        if self.slices.len() < SLICE_COUNTS[0] {
            self.slices = default.slices;
        }
        let count = SLICE_COUNTS.into_iter().find(|count| *count >= self.slices.len());
        self.set_slice_count(count.unwrap_or(SLICE_COUNTS[2]));
        if Shortcut::parse(&self.mouse).is_none() {
            self.mouse = default.mouse;
        }
        if Shortcut::parse(&self.keyboard).is_none() {
            self.keyboard = default.keyboard;
        }
        let size = FORMER_SIZES.get(self.size).copied().unwrap_or(self.size);
        self.size = size.clamp(SMALLEST, LARGEST);
        self.center = self.center.clamp(SMALLEST_CENTER, LARGEST_CENTER);
        self
    }

    pub fn shortcuts(&self) -> Vec<Shortcut> {
        [&self.mouse, &self.keyboard]
            .into_iter()
            .filter_map(|text| Shortcut::parse(text))
            .collect()
    }

    pub fn set_shortcut(&mut self, shortcut: Shortcut) {
        match shortcut.trigger {
            Trigger::Mouse(_) => self.mouse = shortcut.text(),
            Trigger::Key(_) => self.keyboard = shortcut.text(),
        }
    }

    pub fn put(&mut self, tool: Tool, slice: usize) {
        let Some(replaced) = self.slices.get(slice).copied() else {
            return;
        };
        if let Some(other) = self.slices.iter_mut().find(|used| **used == tool) {
            *other = replaced;
        }
        self.slices[slice] = tool;
    }

    pub fn set_slice_count(&mut self, count: usize) {
        self.slices.truncate(count);
        for tool in WHEEL_TOOLS.into_iter().chain(APP_TOOLS) {
            if self.slices.len() < count && !self.slices.contains(&tool) {
                self.slices.push(tool);
            }
        }
    }

    pub fn motion(&self) -> Motion {
        self.motion.unwrap_or_else(used_motion)
    }

    pub fn center_scale(&self) -> f32 {
        self.center as f32 / USUAL as f32
    }

    pub fn radius(&self) -> f32 {
        USUAL_RADIUS * self.size as f32 / USUAL as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choosing_a_used_tool_swaps_the_slices() {
        let mut settings = WheelSettings::default();
        settings.put(Tool::Cleanup, 0);
        assert_eq!(settings.slices[0], Tool::Cleanup);
        assert!(!settings.slices.contains(&Tool::Scan));
        settings.put(Tool::Settings, 1);
        assert_eq!(settings.slices[1], Tool::Settings);
        assert_eq!(settings.slices[7], Tool::Speed);
    }

    #[test]
    fn every_slice_count_is_filled_with_different_tools() {
        for count in SLICE_COUNTS {
            let mut settings = WheelSettings::default();
            settings.set_slice_count(count);
            assert_eq!(settings.slices.len(), count);
            assert_eq!(settings.clone().repaired(), settings);
        }
    }

    #[test]
    fn broken_values_return_to_the_defaults() {
        let broken = WheelSettings {
            mouse: "Mouse 9".to_owned(),
            keyboard: String::new(),
            slices: vec![Tool::Scan; 6],
            size: 900,
            center: 4,
            ..WheelSettings::default()
        };
        let repaired = broken.repaired();
        assert_eq!(repaired.slices, WheelSettings::default().slices);
        assert_eq!(repaired.shortcuts().len(), 2);
        assert_eq!((repaired.size, repaired.center), (LARGEST, SMALLEST_CENTER));
    }

    #[test]
    fn earlier_size_steps_become_percentages() {
        let size = |size| WheelSettings { size, ..WheelSettings::default() }.repaired().size;
        assert_eq!([0, 2, 4, 30, 137].map(size), [79, 100, 126, SMALLEST, 137]);
    }
}
