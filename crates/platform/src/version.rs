use crate::registry::{self, View};
use windows::Win32::System::Registry::HKEY_LOCAL_MACHINE;

const FOLDER: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Version {
    pub name: String,
    pub edition: String,
    pub build: u32,
}

pub fn version() -> Version {
    let values = registry::values(HKEY_LOCAL_MACHINE, FOLDER, View::Wide);
    let text = |name: &str| {
        let value = values.iter().find(|value| value.name.eq_ignore_ascii_case(name));
        value.and_then(registry::Value::text).unwrap_or_default()
    };
    Version {
        name: text("DisplayVersion"),
        edition: text("EditionID"),
        build: text("CurrentBuildNumber").parse().unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_windows_is_known() {
        let version = version();
        assert!(version.build >= 10_240 && !version.edition.is_empty());
    }
}
