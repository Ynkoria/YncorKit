use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, VIRTUAL_KEY,
    VK_CONTROL, VK_MENU, VK_SHIFT,
};

pub fn is_shift_down() -> bool {
    is_down(VK_SHIFT)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trigger {
    Mouse(u8),
    Key(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shortcut {
    pub control: bool,
    pub alt: bool,
    pub shift: bool,
    pub trigger: Trigger,
}

impl Shortcut {
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts: Vec<_> = text.split('+').map(str::trim).collect();
        let trigger = parse_trigger(parts.pop()?)?;
        let known = parts.iter().all(|part| ["Ctrl", "Alt", "Shift"].contains(part));
        let has = |name| parts.contains(&name);
        let shortcut = Self {
            control: has("Ctrl"),
            alt: has("Alt"),
            shift: has("Shift"),
            trigger,
        };
        (known && shortcut.is_allowed()).then_some(shortcut)
    }

    pub fn text(self) -> String {
        let mut parts: Vec<String> = [
            (self.control, "Ctrl"),
            (self.alt, "Alt"),
            (self.shift, "Shift"),
        ]
        .into_iter()
        .filter(|(used, _)| *used)
        .map(|(_, name)| name.to_owned())
        .collect();
        parts.push(match self.trigger {
            Trigger::Mouse(button) => format!("Mouse {button}"),
            Trigger::Key(0x20) => "Space".to_owned(),
            Trigger::Key(key @ 0x70..=0x7b) => format!("F{}", key - 0x6f),
            Trigger::Key(key) => char::from(key).to_string(),
        });
        parts.join(" + ")
    }

    pub fn is_allowed(self) -> bool {
        self.control || self.alt
    }

    pub(super) fn with_pressed_keys(trigger: Trigger) -> Self {
        Self {
            control: is_down(VK_CONTROL),
            alt: is_down(VK_MENU),
            shift: is_down(VK_SHIFT),
            trigger,
        }
    }

    pub(super) fn modifiers(self) -> HOT_KEY_MODIFIERS {
        [
            (self.control, MOD_CONTROL),
            (self.alt, MOD_ALT),
            (self.shift, MOD_SHIFT),
        ]
        .into_iter()
        .filter(|(used, _)| *used)
        .fold(MOD_NOREPEAT, |all, (_, modifier)| all | modifier)
    }
}

fn parse_trigger(text: &str) -> Option<Trigger> {
    if let Some(button) = text.strip_prefix("Mouse ") {
        let button = button.parse().ok().filter(|button| (3..=5).contains(button));
        return button.map(Trigger::Mouse);
    }
    if text.eq_ignore_ascii_case("space") {
        return Some(Trigger::Key(0x20));
    }
    if let [letter] = text.as_bytes() {
        return letter
            .is_ascii_alphanumeric()
            .then(|| Trigger::Key(letter.to_ascii_uppercase()));
    }
    let number: u8 = text.strip_prefix(['F', 'f'])?.parse().ok()?;
    (1..=12).contains(&number).then(|| Trigger::Key(0x6f + number))
}

fn is_down(key: VIRTUAL_KEY) -> bool {
    unsafe { GetAsyncKeyState(key.0.into()) < 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcuts_survive_a_round_trip() {
        for text in ["Alt + Mouse 5", "Alt + Shift + Space", "Ctrl + Shift + K", "Ctrl + F12"] {
            assert_eq!(Shortcut::parse(text).map(Shortcut::text).as_deref(), Some(text));
        }
    }

    #[test]
    fn shortcuts_that_would_block_normal_typing_are_refused() {
        for text in ["K", "Shift + K", "Mouse 4", "Alt + Mouse 1", "Win + K", "Alt + Mouse 6", ""] {
            assert_eq!(Shortcut::parse(text), None, "{text}");
        }
    }
}
