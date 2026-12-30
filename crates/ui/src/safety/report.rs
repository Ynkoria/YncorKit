use super::{Crash, part::part_of};
use crate::language::Translation;
use yncorkit_platform::version::{Version, version};

pub const PAGE: &str = "https://github.com/Ynkoria/YncorKit/issues/new?template=bug_report.yml";
const FIRST_OF_11: u32 = 22_000;
const LONGEST_NAME: usize = 8;

pub fn report(crash: &Crash, language: &str) -> String {
    let used = if language == "tr" { "tr" } else { "en" };
    written(crash, &version(), &Translation::new(used))
}

fn written(crash: &Crash, windows: &Version, translation: &Translation) -> String {
    let name = |name: &str| translation.get(name).to_string();
    let edition = if windows.build >= FIRST_OF_11 { 11 } else { 10 };
    let update = kept(&windows.name, |letter| letter.is_ascii_alphanumeric());
    let version = kept(&crash.version, |letter| letter.is_ascii_digit() || letter == '.');
    let number = if crash.code == 0 { String::new() } else { format!(" (0x{:08X})", crash.code) };
    let lines = [
        name("report.title"),
        format!("{}: {}", name("report.code"), crash.mark()),
        format!("YncorKit: {version}"),
        format!("Windows: {edition} {update} ({})", windows.build),
        format!("{}: {}", name("report.part"), name(part_of(&crash.place))),
        format!("{}: {}{number}", name("report.error"), name(crash.reason())),
    ];
    lines.join("\n")
}

fn kept(text: &str, is_allowed: impl Fn(char) -> bool) -> String {
    text.chars().filter(|letter| is_allowed(*letter)).take(LONGEST_NAME).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const STARTS: [&str; 6] = ["YncorKit error", "Error code: YK-", "YncorKit: ", "Windows: ", "Feature: ", "Error: "];

    fn windows() -> Version {
        Version { name: "26H2".into(), edition: "Ayse's PC".into(), build: 26_300 }
    }

    #[test]
    fn nothing_personal_can_enter_the_report() {
        let secret = r"C:\Users\Ayse Kaya\Desktop\secret plan.docx:12";
        let mut crash = Crash::new(0xC000_0409, secret.into());
        crash.version = r"0.1.0 C:\Users\Ayse".into();
        let version = Version { name: r"26H2 \\AYSE-PC".into(), ..windows() };
        for language in ["en", "tr"] {
            let text = written(&crash, &version, &Translation::new(language));
            for part in ["Ayse", "AYSE-PC", "Kaya", "Users", "Desktop", "secret", "docx", "\\", "/"] {
                assert!(!text.contains(part), "{part} is in {text}");
            }
        }
    }

    #[test]
    fn the_report_has_only_the_allowed_lines() {
        let places = ["", "ui/src/taskbar/bar/state.rs:12", "gpui/src/window.rs:4"];
        for place in places {
            let text = written(&Crash::new(0xC000_0005, place.into()), &windows(), &Translation::new("en"));
            let lines: Vec<_> = text.lines().collect();
            assert_eq!(lines.len(), STARTS.len());
            assert!(lines.iter().zip(STARTS).all(|(line, start)| line.starts_with(start)), "{text}");
            assert!(!text.contains(".rs"));
        }
    }

    #[test]
    fn the_real_report_never_holds_the_account_or_computer_name() {
        let text = report(&Crash::new(0xC000_0005, String::new()), "tr").to_lowercase();
        for name in ["USERNAME", "COMPUTERNAME", "USERPROFILE"] {
            if let Ok(value) = std::env::var(name).map(|value| value.to_lowercase()) {
                assert!(value.len() < 3 || !text.contains(&value));
            }
        }
    }

    #[test]
    fn the_same_error_has_the_same_code_everywhere() {
        let place = |line: u32| Crash::new(0xC000_0409, format!("ui/src/a.rs:{line}")).mark();
        assert_eq!(place(4), place(4));
        assert_ne!(place(4), place(5));
        assert_eq!(Crash::new(0xC000_0005, String::new()).mark(), "YK-C0000005");
    }
}
