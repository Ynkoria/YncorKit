use super::Risky;

const TASKBAR: &str = "menu.taskbar";
const WHEEL: &str = "menu.wheel";
const RECORDER: &str = "menu.recorder";
const EDITOR: &str = "menu.editor";
const DEVELOPER: &str = "menu.developer";
const MEDIA: &str = "crash.feature.media_pin";
pub const UNKNOWN: &str = "crash.part_unknown";

const PARTS: [(&str, &str); 39] = [
    ("platform/src/bar/", TASKBAR),
    ("platform/src/pin.rs", MEDIA),
    ("platform/src/shortcut/", WHEEL),
    ("ui/src/taskbar/", TASKBAR),
    ("ui/src/pages/taskbar/", TASKBAR),
    ("ui/src/main_window/taskbar/", TASKBAR),
    ("audio/src/", TASKBAR),
    ("ui/src/wheel/media_pin", MEDIA),
    ("ui/src/wheel/panel/media", MEDIA),
    ("ui/src/wheel/", WHEEL),
    ("ui/src/pages/wheel/", WHEEL),
    ("ui/src/main_window/wheel", WHEEL),
    ("editor/src/", EDITOR),
    ("ui/src/pages/editor/", EDITOR),
    ("ui/src/main_window/editor/", EDITOR),
    ("recorder/src/", RECORDER),
    ("video/src/", RECORDER),
    ("ui/src/pages/recorder/", RECORDER),
    ("ui/src/main_window/filming", RECORDER),
    ("ui/src/main_window/replay", RECORDER),
    ("ui/src/main_window/preview", RECORDER),
    ("mods/src/", DEVELOPER),
    ("ui/src/pages/developer/", DEVELOPER),
    ("ui/src/main_window/automation", DEVELOPER),
    ("ui/src/main_window/developer", DEVELOPER),
    ("cleanup/src/", "menu.cleaning"),
    ("ui/src/pages/cleanup/", "menu.cleaning"),
    ("ui/src/main_window/cleanup", "menu.cleaning"),
    ("scan/src/", "menu.scan"),
    ("performance/src/", "menu.performance"),
    ("startup/src/", "menu.startup"),
    ("notebook/src/", "menu.notes"),
    ("ui/src/pages/notes", "menu.notes"),
    ("ui/src/pages/saved/", "menu.saved"),
    ("ui/src/pages/videos/", "menu.videos"),
    ("ui/src/pages/theme/", "menu.theme"),
    ("ui/src/", "crash.part_window"),
    ("platform/src/", "crash.part_window"),
    ("gpui", "crash.part_drawing"),
];

pub fn part_of(place: &str) -> &'static str {
    let known = PARTS.iter().find(|(start, _)| place.starts_with(start));
    known.map_or(UNKNOWN, |(_, name)| name)
}

pub fn is_suspect(risky: Risky, place: &str) -> bool {
    let part = part_of(place);
    match risky {
        Risky::Taskbar | Risky::WindowsBar | Risky::Corners | Risky::Frame => part == TASKBAR,
        Risky::MediaPin => part == MEDIA,
        Risky::Mods => part == DEVELOPER,
        Risky::Wheel => part == WHEEL,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_names_only_a_known_part() {
        assert_eq!(part_of("ui/src/taskbar/bar/state.rs:12"), TASKBAR);
        assert_eq!(part_of("ui/src/wheel/media_pin.rs:3"), MEDIA);
        assert_eq!(part_of("gpui-fast-0.1.24/src/window.rs:9"), "crash.part_drawing");
        assert_eq!(part_of("C:/Users/someone/secret.txt:1"), UNKNOWN);
        assert_eq!(part_of(""), UNKNOWN);
        assert!(is_suspect(Risky::Wheel, "ui/src/wheel/mod.rs:1"));
        assert!(!is_suspect(Risky::Taskbar, "ui/src/wheel/mod.rs:1"));
    }
}
