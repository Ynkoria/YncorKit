use crate::style::Motion;
use crate::wheel::Tool;
use std::path::PathBuf;
use super::*;

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let name = format!("yncorkit-settings-{name}-{}", std::process::id());
        let folder = Self(std::env::temp_dir().join(name));
        let _ = fs::remove_dir_all(&folder.0);
        assert!(fs::create_dir_all(&folder.0).is_ok());
        folder
    }

    fn with(name: &str, content: &str) -> Self {
        let folder = Self::new(name);
        assert!(fs::write(folder.0.join(FILE_NAME), content).is_ok());
        folder
    }

    fn damaged(&self) -> Option<String> {
        fs::read_to_string(self.0.join(DAMAGED_NAME)).ok()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn changed() -> Settings {
    Settings {
        language: Some("tr".to_owned()),
        period: Period::All,
        streaming_mode: true,
        developer: true,
        closed_groups: vec!["menu.saved".to_owned()],
        closed_features: vec![crate::feature::Feature::Editor],
        closed_tools: vec![crate::module::Module::Proxy],
        saved_as_list: true,
        sounds: SoundSettings { enabled: false, volume: 70 },
        wheel: WheelSettings::default(),
        theme: Theme { accent: 0x123456, motion: Motion::Off, ..Theme::default() },
        tools: ToolOptions { in_app: vec![Tool::Speed], ..ToolOptions::default() },
        paused: crate::safety::Paused { taskbar: true, ..Default::default() },
        taskbar: BarSettings { enabled: true, ..BarSettings::default() },
    }
}

#[test]
fn settings_survive_a_round_trip() {
    let folder = Folder::new("round");
    assert!(write_to(&folder.0, &changed().written().unwrap_or_default()).is_ok());
    let loaded = load_from(&folder.0);
    assert_eq!(loaded.settings, changed());
    assert!(loaded.can_save && loaded.problem.is_none() && folder.damaged().is_none());
}

#[test]
fn a_missing_file_is_not_a_problem() {
    let loaded = load_from(&Folder::new("missing").0);
    assert_eq!(loaded.settings, Settings::default());
    assert!(loaded.can_save && loaded.problem.is_none());
}

#[test]
fn one_wrong_value_does_not_reset_the_rest() {
    let content = toml::to_string(&changed()).unwrap_or_default();
    let broken = content.replace("streaming_mode = true", "streaming_mode = 7");
    let broken = broken.replace("motion = ", "motion = 5 #");
    assert_ne!(content, broken);
    let folder = Folder::with("value", &broken);
    let loaded = load_from(&folder.0);
    let mut expected = changed();
    expected.streaming_mode = false;
    expected.theme.motion = Theme::default().motion;
    assert_eq!(loaded.settings, expected);
    assert_eq!(loaded.problem, Some("problem.damaged_settings"));
    assert_eq!(folder.damaged(), Some(broken));
}

#[test]
fn an_unreadable_file_is_kept_aside() {
    let folder = Folder::with("cut", "language = \"tr\"\n[wheel\nsize");
    let loaded = load_from(&folder.0);
    assert_eq!(loaded.settings, Settings::default());
    assert!(loaded.can_save && folder.damaged().is_some());
}

#[test]
fn a_file_that_cannot_be_kept_aside_is_not_replaced() {
    let folder = Folder::with("locked", "[wheel");
    assert!(fs::create_dir(folder.0.join(DAMAGED_NAME)).is_ok());
    let loaded = load_from(&folder.0);
    assert!(!loaded.can_save);
    assert_eq!(loaded.problem, Some("problem.unreadable_settings"));
}
