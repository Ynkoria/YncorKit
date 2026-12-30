use super::choice::choices;
use super::{AtRest, Mood, MusicStyle, Tint};

pub const OFFSET: [u32; 2] = [0, 400];

choices!(Near { Fade = "fade", Stay = "stay" });

choices!(Layer { Above = "above", Behind = "behind" });

choices!(Shade { Light = "light", Strong = "strong", Off = "off" });

choices!(Share { Together = "together", Shared = "shared", Turns = "turns" });

pub(super) fn sound(tint: Tint, at_rest: AtRest, mood: Mood, speed: u32) -> MusicStyle {
    let mut style = MusicStyle { tint, at_rest, speed, rate: 30, ..MusicStyle::default() };
    style.choose_mood(mood);
    style
}
