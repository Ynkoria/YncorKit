use super::choice::choices;
use super::decor::{Near, OFFSET, sound};
use super::{AtRest, Mood, MusicStyle, Tint};
use crate::taskbar::visuals::frames::Figure;
use serde::{Deserialize, Serialize};

pub const FRAME: [u32; 2] = [16, 72];

choices!(Span { Screen = "screen", Free = "free", Window = "window" });

choices!(Room { Inside = "inside", Over = "over" });

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FrameStyle {
    pub enabled: bool,
    pub figure: Figure,
    pub variant: u32,
    pub span: Span,
    pub room: Room,
    pub sides: [bool; 4],
    pub thickness: u32,
    pub inset: u32,
    pub shadow: u32,
    pub near: Near,
    pub is_private: bool,
    pub music: MusicStyle,
}

impl Default for FrameStyle {
    fn default() -> Self {
        Self {
            enabled: false,
            figure: Figure::default(),
            variant: Figure::default().start(),
            span: Span::Screen,
            room: Room::Inside,
            sides: [true; 4],
            thickness: 36,
            inset: 0,
            shadow: 45,
            near: Near::Fade,
            is_private: false,
            music: sound(Tint::Theme, AtRest::Hide, Mood::Lively, 120),
        }
    }
}

impl FrameStyle {
    pub fn repaired(mut self) -> Self {
        self.thickness = self.thickness.clamp(FRAME[0], FRAME[1]);
        self.inset = self.inset.min(OFFSET[1]);
        self.shadow = self.shadow.min(100);
        self.variant %= 3;
        self.music = self.music.repaired();
        self
    }

    pub fn choose_figure(&mut self, figure: Figure) {
        if self.figure != figure {
            (self.figure, self.variant) = (figure, figure.start());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_frame_starts_closed_and_repairs_wild_values() {
        let style = FrameStyle::default();
        assert!(!style.enabled && style.clone().repaired() == style);
        let wild = FrameStyle { thickness: 900, variant: 8, shadow: 400, ..style }.repaired();
        assert_eq!((wild.thickness, wild.variant, wild.shadow), (FRAME[1], 2, 100));
    }
}
