use gpui::*;
use std::cell::{Cell, RefCell};
use std::time::Duration;
use super::logo::{Shades, shades};
use super::theme::{Base, FONTS, Motion, NORMAL_CORNER, NORMAL_GLASS, NORMAL_GLOW, PageMotion, Theme};
use yncorkit_colors::{Color, contrast};

const DARKEST: f32 = 22.;
const LIGHTEST: f32 = 238.;
const DESIGN_SURFACE: u32 = 0x292a2f;
const INKS: [u32; 2] = [0xffffff, 0x1c1719];
const READABLE: f32 = 4.5;

#[derive(Clone, Copy)]
pub struct Colors {
    base: Base,
    is_design: bool,
    pub accent: u32,
    pub glow: u32,
    pub highlight: u32,
    pub text: u32,
    pub muted: u32,
    pub surface: u32,
    pub on_accent: u32,
    pub on_highlight: u32,
    signals: [u32; 3],
    logo: Shades,
    glass: f32,
    clearness: f32,
    corner: f32,
    glow_strength: f32,
    text_scale: f32,
    motion: Motion,
    page_motion: PageMotion,
}

thread_local! {
    static COLORS: Cell<Colors> = Cell::new(Colors::new(&Theme::default()));
    static SCRIPT_FONT: Cell<Option<&str>> = const { Cell::new(None) };
    static FONT: RefCell<SharedString> = const { RefCell::new(SharedString::new_static(FONTS[0])) };
}

impl Colors {
    pub fn new(theme: &Theme) -> Self {
        let base = theme.base;
        let surface = base.tone(DESIGN_SURFACE);
        let is_design = base == Base::Graphite && theme.accent == Base::Graphite.colors().0;
        let highlight = if is_design {
            Base::Graphite.colors().1
        } else {
            let pale = if base.is_light() { theme.accent } else { mix(theme.accent, 0xffffff, 0.2) };
            readable(pale, surface)
        };
        let half = mix(surface, theme.accent, 0.5);
        Self {
            base,
            is_design,
            accent: theme.accent,
            glow: theme.glow,
            highlight,
            text: base.tone(0xeeecec),
            muted: readable(base.tone(0xaaa8ab), surface),
            surface,
            on_accent: ink(&[theme.accent, half]),
            on_highlight: ink(&[highlight]),
            signals: [0x86c7a0, 0xe6bf6a, 0xeb9673].map(|color| readable(color, surface)),
            logo: shades(highlight, is_design),
            glass: theme.glass as f32 / NORMAL_GLASS as f32,
            clearness: theme.clearness as f32 / 100.,
            corner: theme.corner as f32 / NORMAL_CORNER as f32,
            glow_strength: theme.glow_strength as f32 / NORMAL_GLOW as f32,
            text_scale: theme.text_size.scale(),
            motion: theme.motion,
            page_motion: theme.page_motion,
        }
    }

    pub fn tone(&self, color: u32) -> u32 {
        self.base.tone(color)
    }
}

impl Base {
    pub fn is_light(self) -> bool {
        self == Self::Ice
    }

    pub fn tone(self, color: u32) -> u32 {
        let (dark, light) = match self {
            Self::Graphite => return color,
            Self::Onyx => (0x0f0e0c, 0xf2ede2),
            Self::Obsidian => (0x121213, 0xe8e8ea),
            Self::Neon => (0x0c0a1e, 0xeeeafc),
            Self::Ice => (0xe9f0f4, 0x16232c),
        };
        let sum: u32 = [16, 8, 0].map(|shift| (color >> shift) & 0xff).iter().sum();
        mix(dark, light, (sum as f32 / 3. - DARKEST) / (LIGHTEST - DARKEST))
    }
}

pub fn use_theme(theme: &Theme) {
    COLORS.set(Colors::new(theme));
    FONT.replace(theme.font.clone().into());
}

pub fn mix(first: u32, second: u32, part: f32) -> u32 {
    let channel = |shift: u32| {
        let [first, second] = [first, second].map(|color| ((color >> shift) & 0xff) as f32);
        ((first + (second - first) * part).round().clamp(0., 255.) as u32) << shift
    };
    channel(16) | channel(8) | channel(0)
}

fn difference(first: u32, second: u32) -> f32 {
    contrast(Color::from(first), Color::from(second))
}

fn ink(backs: &[u32]) -> u32 {
    let worst = |ink| backs.iter().map(|back| difference(ink, *back)).fold(f32::MAX, f32::min);
    if worst(INKS[0]) >= worst(INKS[1]).min(3.) { INKS[0] } else { INKS[1] }
}

fn readable(color: u32, back: u32) -> u32 {
    let [white, black] = [0xffffff, 0x000000].map(|end| difference(end, back));
    let end = if white > black { 0xffffff } else { 0x000000 };
    (0..=10)
        .map(|step| mix(color, end, step as f32 / 10.))
        .find(|color| difference(*color, back) >= READABLE)
        .unwrap_or(end)
}

macro_rules! colors {
    ($($name:ident: $field:ident),* $(,)?) => {
        $(pub fn $name() -> u32 {
            COLORS.get().$field
        })*
    };
}

colors! {
    accent_color: accent,
    glow_color: glow,
    highlight_color: highlight,
    text_color: text,
    muted_color: muted,
    surface_color: surface,
    on_accent: on_accent,
    on_highlight: on_highlight,
}

pub fn accent_fill() -> u32 {
    mix(accent_color(), 0x000000, 0.09)
}

pub fn logo_shades() -> Shades {
    COLORS.get().logo
}

pub fn good_color() -> u32 {
    COLORS.get().signals[0]
}

pub fn caution_color() -> u32 {
    COLORS.get().signals[1]
}

pub fn alert_color() -> u32 {
    COLORS.get().signals[2]
}

pub fn tone(color: u32) -> u32 {
    COLORS.get().tone(color)
}

pub fn tinted(color: u32) -> u32 {
    let colors = COLORS.get();
    if colors.is_design { color } else { colors.highlight }
}

pub fn glowing(color: u32) -> u32 {
    let colors = COLORS.get();
    if colors.is_design && colors.glow == Base::Graphite.colors().1 { color } else { colors.glow }
}

pub fn glass() -> f32 {
    COLORS.get().glass
}

pub fn glass_alpha() -> u32 {
    let clearness = COLORS.get().clearness;
    (255. * (1. - 0.35 * clearness.powi(3))) as u32
}

pub fn glow_strength(strength: u32) -> u32 {
    ((strength as f32 * COLORS.get().glow_strength) as u32).min(0xff)
}

pub fn corner_size(size: f32) -> Pixels {
    px(size * COLORS.get().corner)
}

pub fn corner_scale() -> f32 {
    COLORS.get().corner
}

pub fn font_size(size: f32) -> Pixels {
    px(size * COLORS.get().text_scale)
}

pub fn use_script(language: &str) {
    SCRIPT_FONT.set(match language {
        "ja" => Some("Yu Gothic UI"),
        "ko" => Some("Malgun Gothic"),
        "zh" => Some("Microsoft YaHei UI"),
        _ => None,
    });
}

pub fn app_font() -> Font {
    let mut font = font(FONT.with_borrow(Clone::clone));
    font.fallbacks = SCRIPT_FONT.get().map(|name| FontFallbacks::from_fonts(vec![name.to_owned()]));
    font
}

pub fn script_font() -> SharedString {
    SCRIPT_FONT.get().map_or_else(|| FONT.with_borrow(Clone::clone), SharedString::new_static)
}

pub fn used_motion() -> Motion {
    COLORS.get().motion
}

pub fn page_motion() -> PageMotion {
    COLORS.get().page_motion
}

pub fn motion_time(smooth: Duration) -> Duration {
    COLORS.get().motion.time(smooth)
}

#[cfg(test)]
mod tests {
    use super::super::theme::{Base, Theme};
    use super::{Colors, DESIGN_SURFACE, READABLE, difference, mix};

    fn check(theme: &Theme) {
        let colors = Colors::new(theme);
        let name = format!("{:?} {:06x}", theme.base, theme.accent);
        for color in [colors.text, colors.muted, colors.highlight].into_iter().chain(colors.signals) {
            assert!(difference(color, colors.surface) >= READABLE, "{name} {color:06x}");
        }
        let half = mix(colors.surface, theme.accent, 0.5);
        for (text, back) in [
            (colors.on_accent, theme.accent),
            (colors.on_accent, half),
            (colors.on_highlight, colors.highlight),
        ] {
            assert!(difference(text, back) >= 2.9, "{name} {text:06x} on {back:06x}");
        }
    }

    #[test]
    fn texts_are_readable_in_every_theme() {
        for base in Base::ALL {
            let mut theme = Theme::default();
            theme.choose_base(base);
            check(&theme);
            for accent in [0x000000, 0xffffff, 0xffff00, 0x0000ff, 0x808080, 0xb76e79] {
                check(&Theme { accent, ..theme.clone() });
            }
        }
    }

    #[test]
    fn the_first_theme_keeps_the_designed_colors() {
        let colors = Colors::new(&Theme::default());
        assert_eq!((colors.highlight, colors.surface), (0xe5b5aa, DESIGN_SURFACE));
        assert_eq!((colors.text, colors.muted), (0xeeecec, 0xaaa8ab));
        assert_eq!(colors.on_accent, 0xffffff);
    }
}
