mod behavior;
pub(crate) mod choice;
mod color;
mod corners;
mod decor;
mod frame;
mod music;
mod parts;
mod pins;
mod shape;
mod styles;

pub use behavior::{BehaviorStyle, Space};
pub use color::{ColorStyle, Fill, Guard, Ink, Special};
pub use corners::{Bunch, Corner, CornerStyle, Low, SIZE};
pub use decor::{Layer, Near, OFFSET, Shade, Share};
pub use frame::{FRAME, FrameStyle, Room, Span};
pub use music::{
    AtRest, BRIGHTNESS, DELAY, Mood, MusicStyle, Place, RATES, SPEED, Saving, Tint, VIVIDNESS, WIDTH,
};
pub use parts::{Part, PartStyle, Side};
pub use pins::{APPS, Group, Link, MOST_PINS, Pin, usual};
pub use shape::{Align, GAP, GROWTH, ICONS, LETTERS, Mark, PART_GAP, SIGNS, SPACING, Shape, ShapeStyle, THICKNESS};
pub use styles::Ready;

use super::IS_OFFERED;
use serde::{Deserialize, Serialize};

pub const MOST_SAVED: usize = 12;
const MOST_COLORS: usize = 10;
const MOST_ABOVE: usize = 60;
const NEWEST: u32 = 1;
const LONGEST_NAME: usize = 40;
const LONGEST_PROGRAM: usize = 120;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BarStyle {
    pub color: ColorStyle,
    pub shape: ShapeStyle,
    pub parts: PartStyle,
    pub music: MusicStyle,
    pub behavior: BehaviorStyle,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedStyle {
    pub name: String,
    pub style: BarStyle,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BarSettings {
    #[serde(default)]
    pub version: u32,
    pub enabled: bool,
    pub hides_windows: bool,
    pub above: Vec<String>,
    pub screen: Option<String>,
    pub colors: Vec<u32>,
    pub style: BarStyle,
    pub corners: CornerStyle,
    pub frame: FrameStyle,
    pub pins: Vec<Pin>,
    pub saved: Vec<SavedStyle>,
}

pub trait Held: Sized + 'static {
    fn of(settings: &BarSettings) -> &Self;
    fn change(settings: &mut BarSettings) -> &mut Self;
    fn music(&mut self) -> &mut MusicStyle;
}

macro_rules! held {
    ($($style:ident in $field:ident),*) => {
        $(impl Held for $style {
            fn of(settings: &BarSettings) -> &Self {
                &settings.$field
            }

            fn change(settings: &mut BarSettings) -> &mut Self {
                &mut settings.$field
            }

            fn music(&mut self) -> &mut MusicStyle {
                &mut self.music
            }
        })*
    };
}

held!(BarStyle in style, CornerStyle in corners, FrameStyle in frame);

impl Default for BarSettings {
    fn default() -> Self {
        Self {
            version: NEWEST,
            enabled: false,
            hides_windows: false,
            above: Vec::new(),
            screen: None,
            colors: Vec::new(),
            style: BarStyle::default(),
            corners: CornerStyle::default(),
            frame: FrameStyle::default(),
            pins: usual(),
            saved: Vec::new(),
        }
    }
}

impl BarStyle {
    fn aligns(&self) -> bool {
        self.shape.shape == Shape::Dock || self.shape.shape == Shape::Island && !self.shape.fills_width
    }

    pub fn gathered(&self) -> Side {
        match self.shape.align {
            _ if !self.aligns() => self.parts.gathered().unwrap_or(Side::Middle),
            Align::Start => Side::Left,
            Align::Center => Side::Middle,
            Align::End => Side::Right,
        }
    }

    pub fn gather(&mut self, side: Side) {
        if !self.aligns() {
            return self.parts.gather(side);
        }
        self.shape.align = match side {
            Side::Left => Align::Start,
            Side::Middle => Align::Center,
            Side::Right => Align::End,
        };
    }

    pub fn repaired(self) -> Self {
        Self {
            color: self.color.repaired(),
            shape: self.shape.repaired(),
            parts: self.parts.repaired(),
            music: self.music.repaired(),
            behavior: self.behavior.repaired(),
        }
    }

    pub fn written(&self) -> Option<String> {
        toml::to_string(self).ok()
    }

    pub fn read(content: &str) -> Option<Self> {
        let table: toml::Table = content.parse().ok()?;
        if !table.contains_key("color") || !table.contains_key("shape") {
            return None;
        }
        table.try_into::<Self>().ok().map(Self::repaired)
    }
}

impl BarSettings {
    pub fn repaired(mut self) -> Self {
        self.style = self.style.repaired();
        self.corners = self.corners.repaired();
        self.frame = self.frame.repaired();
        self.pins = pins::repaired(self.pins);
        self.colors.iter_mut().for_each(|color| *color &= 0xffffff);
        self.colors.truncate(MOST_COLORS);
        self.above.retain(|program| !program.is_empty() && program.chars().count() <= LONGEST_PROGRAM);
        self.above.truncate(MOST_ABOVE);
        self.saved.truncate(MOST_SAVED);
        for saved in &mut self.saved {
            saved.name = saved.name.chars().take(LONGEST_NAME).collect();
            saved.style = std::mem::take(&mut saved.style).repaired();
        }
        self
    }

    pub fn renew(&mut self, old_name: &str) {
        if self.version < NEWEST && (self.style == BarStyle::default() || self.save_style(old_name)) {
            (self.version, self.style) = (NEWEST, BarStyle::default());
        }
    }

    pub fn show_pins(&mut self) {
        let parts = &mut self.style.parts;
        if !self.pins.is_empty() && !parts.has(Part::Pins) {
            parts.put(Part::Pins, Some(Side::Left));
        }
    }

    pub fn is_wanted(&self) -> bool {
        IS_OFFERED && (self.enabled || self.corners.enabled || self.frame.enabled)
    }

    pub fn toggle_above(&mut self, program: &str) {
        let program = program.to_lowercase();
        match self.above.iter().position(|known| *known == program) {
            Some(place) => drop(self.above.remove(place)),
            None => self.above.push(program),
        }
    }

    pub fn remember_color(&mut self, color: u32) {
        self.colors.retain(|known| *known != color);
        self.colors.insert(0, color);
        self.colors.truncate(MOST_COLORS);
    }

    pub fn save_style(&mut self, name: &str) -> bool {
        let name: String = name.trim().chars().take(LONGEST_NAME).collect();
        if name.is_empty() {
            return false;
        }
        let style = self.style.clone();
        if let Some(known) = self.saved.iter_mut().find(|saved| saved.name == name) {
            known.style = style;
            return true;
        }
        if self.saved.len() >= MOST_SAVED {
            return false;
        }
        self.saved.push(SavedStyle { name, style });
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wheel::Tool;

    #[test]
    fn the_bar_is_off_until_it_is_wanted() {
        assert!(!BarSettings::default().enabled);
        assert_eq!(BarSettings::default().repaired(), BarSettings::default());
    }

    #[test]
    fn everything_survives_being_written() {
        let link = Link { name: "a".into(), target: "C:\\a.exe".into(), program: None };
        let mut settings = BarSettings { enabled: true, ..BarSettings::default() };
        settings.pins = vec![
            Pin::Tool(Tool::Ruler),
            Pin::Link(link.clone()),
            Pin::Group(Group { name: "g".into(), links: vec![link] }),
        ];
        settings.style = Ready::Dock.style();
        assert!(settings.save_style(" Mine "));
        let written = toml::to_string(&settings).unwrap_or_default();
        assert_eq!(toml::from_str(&written).ok(), Some(settings));
    }

    #[test]
    fn an_older_look_is_kept_under_its_name() {
        let mut old = BarSettings { version: 0, style: Ready::Dock.style(), ..BarSettings::default() };
        old.renew("Before");
        assert_eq!((old.version, &old.style), (NEWEST, &BarStyle::default()));
        assert_eq!(old.saved[0].style, Ready::Dock.style());
        old.style = Ready::Rose.style();
        old.renew("Before");
        assert_eq!((old.style, old.saved.len()), (Ready::Rose.style(), 1));
        assert_eq!(toml::from_str::<BarSettings>("enabled = true").map(|bar| bar.version), Ok(0));
    }

    #[test]
    fn a_new_shortcut_brings_its_part() {
        let mut settings = BarSettings::default();
        assert!(!settings.style.parts.has(Part::Pins));
        settings.show_pins();
        assert_eq!(settings.style.parts.left, [Part::Pins]);
    }

    #[test]
    fn a_style_file_is_read_only_when_it_is_one() {
        let style = Ready::Rose.style();
        let written = style.written().unwrap_or_default();
        assert_eq!(BarStyle::read(&written), Some(style));
        assert_eq!(BarStyle::read("a = 1"), None);
        assert_eq!(BarStyle::read("not a file"), None);
        let wild = "[color]\ndim = 5000\n[shape]\nthickness = 9000\n";
        let read = BarStyle::read(wild).map(|style| (style.color.dim, style.shape.thickness));
        assert_eq!(read, Some((90, THICKNESS[1])));
    }

    #[test]
    fn a_program_ends_above_the_bar_until_it_is_taken_back() {
        let mut settings = BarSettings::default();
        settings.toggle_above("Code");
        settings.toggle_above("Discord");
        assert_eq!(settings.above, ["code", "discord"]);
        settings.toggle_above("CODE");
        assert_eq!(settings.repaired().above, ["discord"]);
    }

    #[test]
    fn the_newest_colors_come_first() {
        let mut settings = BarSettings::default();
        (0..20).chain([15]).for_each(|color| settings.remember_color(color));
        assert_eq!((settings.colors.len(), settings.colors[0], settings.colors[1]), (MOST_COLORS, 15, 19));
    }
}
