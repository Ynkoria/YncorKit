use gpui::*;
use super::{glass, glass_alpha, text_color, tone};

pub fn blend(angle: f32, first: impl Into<Hsla>, last: impl Into<Hsla>) -> Background {
    linear_gradient(angle, linear_color_stop(first, 0.), linear_color_stop(last, 1.))
}

pub fn faded(color: u32, alpha: u32) -> Rgba {
    rgba((color << 8) | alpha.min(0xff))
}

pub fn shade(strength: u32) -> Rgba {
    faded(text_color(), strength)
}

pub fn line_color() -> Hsla {
    shade(0x24).into()
}

pub fn menu_color() -> Background {
    blend(180., rgb(tone(0x24282b)), rgb(tone(0x25262b)))
}

pub fn background(is_clear: bool) -> Background {
    let alpha = if is_clear { glass_alpha() } else { 0xff };
    blend(160., faded(tone(0x1b1a1f), alpha), faded(tone(0x16171b), alpha))
}

pub fn header_color() -> Background {
    blend(180., faded(tone(0x2a2a2f), 0xb0), faded(tone(0x323136), 0xb0))
}

pub fn panel_color() -> Background {
    let alpha = 0xff - (0x17 as f32 * glass()) as u32;
    let sheen = |light: f32, dark: f32| {
        let level = 41. + (if glass() > 0. { light - 41. } else { 0. }) * glass();
        let blue = level + dark;
        let color = ((level as u32) << 16) | ((level as u32) << 8) | blue as u32;
        faded(tone(color), alpha)
    };
    blend(170., sheen(47., 5.), sheen(35., 6.))
}

pub fn chosen_color(color: u32) -> Background {
    blend(180., faded(color, 0x3c), faded(color, 0x28))
}
