use std::collections::BTreeSet;
use super::*;
use yncorkit_actions::{ALL_ACTIONS, ALL_REPAIRS, Action, Services};

fn load(code: &str) -> Texts {
    let texts = built_in(code).iter();
    texts.map(|(name, text)| ((*name).to_owned(), (*text).into())).collect()
}

fn placeholders(text: &str) -> BTreeSet<&str> {
    text.split('{')
        .skip(1)
        .filter_map(|p| p.split('}').next())
        .collect()
}

#[test]
fn all_languages_share_keys_and_placeholders() {
    let fallback = load(FALLBACK);
    for (code, _) in LANGUAGES {
        let texts = load(code);
        let names: BTreeSet<_> = texts.keys().collect();
        assert_eq!(names, fallback.keys().collect(), "{code}");
        for (name, text) in &texts {
            assert_eq!(
                placeholders(text),
                placeholders(&fallback[name]),
                "{code}: {name}"
            );
        }
    }
}

#[test]
fn windows_language_is_used_when_supported() {
    let names = ["tr-TR", "en-GB", "ja-JP", "zh-CN", "zh-Hans-SG", "pt-PT", "ru"].map(supported);
    assert_eq!(names, ["tr", "en", "ja", "zh", "zh", "pt", "ru"].map(Some));
    assert_eq!(["it-IT", "zh-TW", "zh-Hant-HK", ""].map(supported), [None; 4]);
    assert_eq!(Translation::choose(Some("ko")).selected, "ko");
}

#[test]
fn dates_follow_the_language() {
    let write = |code| format_date(&Translation::new(code), "2024-03-09");
    assert_eq!(["tr", "en", "ja"].map(write), ["09.03.2024", "2024-03-09", "2024/03/09"]);
}

#[test]
fn missing_text_falls_back_to_english() {
    let mut translation = Translation::new("tr");
    assert_eq!(translation.get("menu.settings"), "Ayarlar");
    translation.texts = &[];
    assert_eq!(translation.get("menu.settings"), "Settings");
}

#[test]
fn search_handles_turkish_letters() {
    assert_eq!(searchable("İNTERNET Onar"), "internet onar");
    assert!(searchable("Kopmaları").contains(&searchable("KOPMALARI")));
}

#[test]
fn every_finding_has_text() {
    let current = [
        "unrecognized",
        "offline",
        "name_lookup_failed",
        "disk_full",
        "restart_pending",
        "service_disabled",
        "print_queue_stuck",
        "other_disk_full",
        "device_driver_missing",
        "device_not_started",
        "device_stopped",
        "device_needs_restart",
        "device_no_resources",
        "device_driver_refused",
        "antivirus_weak",
        "firewall_off",
        "windows_unsupported",
    ];
    for name in yncorkit_scan::problem_names().chain(current) {
        let fallback = yncorkit_scan::problem_text(FALLBACK, name).unwrap_or_default();
        for (code, _) in LANGUAGES {
            let text = yncorkit_scan::problem_text(code, name).unwrap_or_default();
            let areas = [&text.title, &text.description, &text.steps];
            assert!(areas.iter().all(|area| !area.is_empty()), "{code}: {name}");
            let expected = [&fallback.title, &fallback.description, &fallback.steps];
            assert_eq!(areas.map(|area| placeholders(area)), expected.map(|area| placeholders(area)), "{code}: {name}");
            let has_subject = areas.iter().any(|area| area.contains("{subject}"));
            assert!(!has_subject || text.private.is_some(), "{code}: {name}");
        }
    }
}

#[test]
fn only_repairable_problems_promise_a_repair() {
    use yncorkit_scan::Status;
    for (name, status) in yncorkit_scan::rule_names() {
        assert_eq!(Action::repair_of(name).is_some(), status == Status::Fixable, "{name}");
    }
    let current = ["name_lookup_failed", "print_queue_stuck"].map(Action::repair_of);
    let services = Services::ALL.map(Action::StartServices).map(Some);
    let found: Vec<_> = current.into_iter().chain(services).flatten().collect();
    assert_eq!(found, ALL_REPAIRS);
}

#[test]
fn every_action_and_cause_has_text() {
    let texts = load(FALLBACK);
    for action in ALL_ACTIONS.into_iter().chain(ALL_REPAIRS) {
        for area in ["title", "done"] {
            let key = format!("tool.{}.{area}", action.name());
            assert!(texts.contains_key(&key), "{key}");
        }
        let key = format!("tool.{}.description", action.name());
        assert_eq!(texts.contains_key(&key), !action.is_repair(), "{key}");
        let key = format!("tool.{}.effect", action.name());
        assert_eq!(texts.contains_key(&key), action.needs_approval(), "{key}");
    }
}

#[test]
fn every_risk_has_text() {
    use yncorkit_risk::{Level, Operation, Reason, Worst};
    let texts = load(FALLBACK);
    let reasons = Reason::ALL.map(|reason| format!("risk.reason.{}", reason.name()));
    let worst = Worst::ALL.map(|worst| format!("risk.worst.{}", worst.name()));
    let levels = Level::ALL.map(|level| format!("risk.{}", level.name()));
    let operations = Operation::ALL.map(|name| format!("risk.operation.{}", name.name()));
    for key in levels.into_iter().chain(operations).chain(reasons).chain(worst) {
        assert!(texts.contains_key(&key), "{key}");
    }
}

#[test]
fn every_performance_result_has_text() {
    use yncorkit_performance::Topic;
    let texts = load(FALLBACK);
    for topic in Topic::ALL {
        for state in ["title", "fine", "attention"] {
            let key = format!("performance.{}.{state}", topic.name());
            assert!(texts.contains_key(&key), "{key}");
        }
        let key = format!("performance.{}.slow", topic.name());
        assert_eq!(texts.contains_key(&key), topic.can_be_slow(), "{key}");
    }
}

#[test]
fn every_mod_piece_has_text() {
    use yncorkit_mods::{FileKind, Folder, Group, Misfit};
    let texts = load(FALLBACK);
    let groups = Group::ALL.iter().map(|group| format!("mods.group.{}", group.name()));
    let pieces = Group::ALL.iter().flat_map(|group| group.pieces());
    let pieces = pieces.map(|piece| format!("mods.piece.{}", piece.name()));
    let folders = Folder::ALL.iter().map(|folder| format!("mods.folder.{}", folder.name()));
    let kinds = FileKind::ALL.iter().map(|kind| format!("mods.kind.{}", kind.name()));
    let misfits = Misfit::ALL.iter().map(|misfit| format!("mods.message.{}", misfit.name()));
    for key in groups.chain(pieces).chain(folders).chain(kinds).chain(misfits) {
        assert!(texts.contains_key(&key), "{key}");
    }
}

#[test]
fn numbers_follow_the_language() {
    let turkish = Translation::new("tr");
    assert_eq!(super::number::format_number(&turkish, 88.24), "88,2");
    assert_eq!(super::number::format_number(&turkish, 312.4), "312");
    assert_eq!(format_size(&Translation::new("en"), 1_610_612_736), "1.5 GB");
}

#[test]
fn counts_are_grouped() {
    let turkish = Translation::new("tr");
    let texts = [7, 820, 8204, 1_048_576].map(|count| format_count(&turkish, count));
    assert_eq!(texts, ["7", "820", "8.204", "1.048.576"]);
}

#[test]
fn built_in_plugins_have_texts_in_every_language() {
    for plugin in yncorkit_plugins::load_all().iter().filter(|plugin| plugin.built_in) {
        for (code, _) in LANGUAGES {
            let mut texts = load(code);
            add(&mut texts, "plugin", plugin.texts(code));
            let mut wanted = vec!["plugin.title".to_owned(), "plugin.description".to_owned()];
            for category in &plugin.cleanup.category {
                wanted.push(format!("plugin.category.{}.title", category.name));
                wanted.push(format!("plugin.category.{}.effect", category.name));
                wanted.push(format!("place.{}", category.place.name()));
            }
            for name in wanted {
                assert!(texts.contains_key(&name), "{code}: {name}");
            }
        }
    }
}
