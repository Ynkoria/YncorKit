use crate::registry::{View, number, values};
use windows::Win32::System::Registry::HKEY_CURRENT_USER;

const THEME: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const ACCENT: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Accent";
const PALETTE: &str = "AccentPalette";
const DARK: u32 = 0x1c1c1c;
const LIGHT: u32 = 0xeeeeee;
const SHADE: u32 = 0x202020;
const BAR_PLACE: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowsLook {
    pub color: u32,
    pub accent: Option<u32>,
    pub is_light: bool,
}

impl Default for WindowsLook {
    fn default() -> Self {
        Self { color: DARK, accent: None, is_light: false }
    }
}

pub fn windows_look() -> WindowsLook {
    let is_on = |name| number(HKEY_CURRENT_USER, THEME, name).is_some_and(|value| value != 0);
    let palette = values(HKEY_CURRENT_USER, ACCENT, View::Wide).into_iter().find(|value| value.name == PALETTE);
    let palette = palette.map(|value| value.data).unwrap_or_default();
    look_of(is_on("SystemUsesLightTheme"), is_on("ColorPrevalence"), is_on("EnableTransparency"), &palette)
}

fn look_of(is_light: bool, is_colored: bool, is_clear: bool, palette: &[u8]) -> WindowsLook {
    let color = |place: usize| {
        let parts = palette.get(place * 4..place * 4 + 3)?;
        Some(u32::from(parts[0]) << 16 | u32::from(parts[1]) << 8 | u32::from(parts[2]))
    };
    let accent = color(if is_light { 4 } else { 1 });
    let colored = color(BAR_PLACE).filter(|_| is_colored && !is_light);
    let color = match colored {
        Some(color) if is_clear => shaded(color),
        Some(color) => color,
        None if is_light => LIGHT,
        None => DARK,
    };
    WindowsLook { color, accent, is_light }
}

fn shaded(color: u32) -> u32 {
    let channel = |shift: u32| {
        let [own, shade] = [color, SHADE].map(|color| color >> shift & 0xff);
        ((own * 82 + shade * 18 + 50) / 100) << shift
    };
    channel(16) | channel(8) | channel(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: [u8; 32] = [
        0xf7, 0xb9, 0x8f, 0, 0xed, 0x97, 0x71, 0, 0xda, 0x5c, 0x3c, 0, 0xd3, 0x46, 0x28, 0, 0xb4, 0x37, 0x1f, 0, 0x8d,
        0x23, 0x14, 0, 0x60, 0x0d, 0x07, 0, 0x88, 0x17, 0x98, 0,
    ];

    #[test]
    fn the_bar_takes_the_color_windows_gives_its_own() {
        assert_eq!(look_of(false, true, true, &RED).color, 0x792216);
        assert_eq!(look_of(false, true, false, &RED).color, 0x8d2314);
        assert_eq!(look_of(false, true, true, &RED).accent, Some(0xed9771));
        assert_eq!(look_of(false, false, true, &RED).color, DARK);
    }

    #[test]
    fn a_light_windows_has_a_light_bar() {
        let look = look_of(true, true, true, &RED);
        assert_eq!((look.color, look.is_light), (LIGHT, true));
        assert_eq!(look_of(false, true, true, &[]), WindowsLook::default());
    }
}
