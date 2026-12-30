use crate::main_window::Page;
use crate::pages::action_icon;
use crate::style::icon;
use crate::taskbar::IS_OFFERED;
use crate::wheel::Tool;
use gpui::Svg;
use serde::{Deserialize, Serialize};
use yncorkit_actions::Action;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Internet,
    Store,
    Windows,
    Care,
    Speed,
}

impl Category {
    pub const ALL: [Self; 5] =
        [Self::Internet, Self::Store, Self::Windows, Self::Care, Self::Speed];

    pub fn name(self) -> &'static str {
        match self {
            Self::Internet => "internet",
            Self::Store => "store",
            Self::Windows => "screen",
            Self::Care => "cleaning",
            Self::Speed => "speed",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Module {
    Scan,
    Speed,
    DnsCache,
    Proxy,
    StoreDownloads,
    StoreCache,
    Explorer,
    Display,
    Cleanup,
    Performance,
    Startup,
    Recorder,
    Taskbar,
}

impl Module {
    pub const ALL: [Self; 13] = [
        Self::Scan,
        Self::Speed,
        Self::DnsCache,
        Self::Proxy,
        Self::StoreDownloads,
        Self::StoreCache,
        Self::Explorer,
        Self::Display,
        Self::Cleanup,
        Self::Performance,
        Self::Startup,
        Self::Recorder,
        Self::Taskbar,
    ];

    pub fn available() -> impl Iterator<Item = Self> {
        let is_there = |module: &Self| match module {
            Self::Taskbar => IS_OFFERED,
            _ => module.action().is_none_or(Action::is_available),
        };
        Self::ALL.into_iter().filter(is_there)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Scan => "scan",
            Self::Speed => "speed",
            Self::DnsCache => "dns_cache",
            Self::Proxy => "proxy",
            Self::StoreDownloads => "store_downloads",
            Self::StoreCache => "store_cache",
            Self::Explorer => "explorer",
            Self::Display => "display",
            Self::Cleanup => "cleanup",
            Self::Performance => "performance",
            Self::Startup => "startup",
            Self::Recorder => "recorder",
            Self::Taskbar => "taskbar",
        }
    }

    pub fn category(self) -> Category {
        match self {
            Self::Speed | Self::DnsCache | Self::Proxy => Category::Internet,
            Self::StoreDownloads | Self::StoreCache => Category::Store,
            Self::Explorer | Self::Display | Self::Recorder | Self::Taskbar => Category::Windows,
            Self::Scan | Self::Cleanup => Category::Care,
            Self::Performance | Self::Startup => Category::Speed,
        }
    }

    pub fn action(self) -> Option<Action> {
        Some(match self {
            Self::DnsCache => Action::DnsCache,
            Self::Proxy => Action::Proxy,
            Self::StoreDownloads => Action::StoreDownloads,
            Self::StoreCache => Action::StoreCache,
            Self::Explorer => Action::Explorer,
            Self::Display => Action::Display,
            _ => return None,
        })
    }

    pub fn page(self) -> Option<Page> {
        Some(match self {
            Self::Scan => Page::Scan,
            Self::Speed => Page::Speed,
            Self::Cleanup => Page::Cleanup,
            Self::Performance => Page::Performance,
            Self::Startup => Page::Startup,
            Self::Recorder => Page::Recorder,
            Self::Taskbar => Page::Taskbar,
            _ => return None,
        })
    }

    pub fn of_page(page: Page) -> Option<Self> {
        Self::ALL.into_iter().find(|module| module.page() == Some(page))
    }

    pub fn of_action(action: Action) -> Option<Self> {
        Self::ALL.into_iter().find(|module| module.action() == Some(action))
    }

    pub fn all_of(tool: Tool) -> Vec<Self> {
        match tool {
            Tool::Internet => vec![Self::DnsCache, Self::Proxy],
            _ => tool.page().and_then(Self::of_page).into_iter().collect(),
        }
    }

    pub fn can_close(self) -> bool {
        self != Self::Scan
    }

    pub fn icon(self) -> Svg {
        match self {
            Self::Scan => icon!("scan"),
            Self::Speed => icon!("speed"),
            Self::Cleanup => icon!("clean"),
            Self::Performance => icon!("gauge"),
            Self::Startup => icon!("fast"),
            Self::Recorder => icon!("record"),
            Self::Taskbar => icon!("taskbar"),
            _ => self.action().map_or_else(|| icon!("toolbox"), action_icon),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_module_does_one_thing() {
        for module in Module::ALL {
            assert_ne!(module.action().is_some(), module.page().is_some(), "{module:?}");
        }
        for action in yncorkit_actions::ALL_ACTIONS {
            assert_eq!(Module::of_action(action).and_then(Module::action), Some(action));
        }
    }

    #[test]
    fn the_taskbar_is_only_there_when_it_is_built_in() {
        assert_eq!(Module::available().any(|module| module == Module::Taskbar), IS_OFFERED);
        let mut settings = crate::settings::Settings::default();
        settings.taskbar.enabled = true;
        settings.taskbar.corners.enabled = true;
        settings.taskbar.frame.enabled = true;
        assert_eq!(settings.taskbar.is_wanted(), IS_OFFERED);
    }

    #[test]
    fn wheel_tools_know_their_modules() {
        assert_eq!(Module::all_of(Tool::Speed), [Module::Speed]);
        assert_eq!(Module::all_of(Tool::Cleanup), [Module::Cleanup]);
        assert_eq!(Module::all_of(Tool::Internet), [Module::DnsCache, Module::Proxy]);
        assert!(Module::all_of(Tool::Settings).is_empty());
        assert!(Module::all_of(Tool::QuickNote).is_empty());
    }
}
