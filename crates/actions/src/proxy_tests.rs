use std::cell::RefCell;
use std::path::Path;
use super::*;

const DIRECT: u32 = 1;
const MANUAL: u32 = 2;
const AUTOMATIC: u32 = 4;

fn in_use() -> ProxySettings {
    ProxySettings {
        flags: DIRECT | MANUAL | AUTOMATIC,
        server: "127.0.0.1:8080".to_owned(),
        bypass: "<local>;*.test".to_owned(),
        script: "http://127.0.0.1/proxy.pac".to_owned(),
    }
}

fn with_proxy(
    name: &str,
    settings: ProxySettings,
    refuses: bool,
    test: impl Fn(&dyn Fn(bool) -> io::Result<Outcome>, &RefCell<ProxySettings>, &Path),
) {
    let folder = std::env::temp_dir().join(format!("yncorkit-proxy-{name}-{}", std::process::id()));
    let system = RefCell::new(settings);
    let proxy = Proxy {
        read: || Ok(system.borrow().clone()),
        apply: |settings: &ProxySettings| {
            if refuses {
                return Err(io::ErrorKind::PermissionDenied.into());
            }
            system.replace(settings.clone());
            Ok(())
        },
        backup: folder.join("proxy-backup.toml"),
    };
    let run = |undo: bool| if undo { proxy.restore() } else { proxy.turn_off() };
    test(&run, &system, &proxy.backup);
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn turning_off_can_be_undone_exactly() {
    with_proxy("undo", in_use(), false, |run, system, backup| {
        assert!(matches!(run(false), Ok(Outcome::Done)));
        assert_eq!(*system.borrow(), ProxySettings { flags: DIRECT, ..in_use() });
        assert!(backup.is_file());
        assert!(matches!(run(true), Ok(Outcome::Done)));
        assert_eq!(*system.borrow(), in_use());
        assert!(!backup.exists());
    });
}

#[test]
fn a_second_press_keeps_the_backup() {
    with_proxy("twice", in_use(), false, |run, system, _| {
        assert!(matches!(run(false), Ok(Outcome::Done)));
        assert!(matches!(run(false), Ok(Outcome::NothingToDo)));
        assert!(matches!(run(true), Ok(Outcome::Done)));
        assert_eq!(*system.borrow(), in_use());
    });
}

#[test]
fn nothing_is_written_when_no_proxy_is_in_use() {
    let direct = ProxySettings { flags: DIRECT, ..in_use() };
    with_proxy("direct", direct.clone(), false, |run, system, backup| {
        assert!(matches!(run(false), Ok(Outcome::NothingToDo)));
        assert!(run(true).is_err());
        assert_eq!(*system.borrow(), direct);
        assert!(!backup.exists());
    });
}

#[test]
fn a_refused_change_is_reported() {
    with_proxy("refused", in_use(), true, |run, system, _| {
        assert!(run(false).is_err());
        assert_eq!(*system.borrow(), in_use());
    });
}

#[test]
fn a_damaged_backup_changes_nothing() {
    with_proxy("damaged", in_use(), false, |run, system, backup| {
        assert!(matches!(run(false), Ok(Outcome::Done)));
        assert!(fs::write(backup, "flags = ").is_ok());
        assert!(run(true).is_err());
        assert_eq!(*system.borrow(), ProxySettings { flags: DIRECT, ..in_use() });
        assert!(backup.is_file());
    });
}
