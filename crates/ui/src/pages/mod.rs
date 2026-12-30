mod about;
mod cleanup;
mod developer;
mod editor;
mod history;
mod home;
mod notes;
mod own_use;
mod performance;
mod plugins;
mod recorder;
mod saved;
mod scan;
mod screenshots;
mod settings;
mod speed;
mod startup;
mod taskbar;
mod theme;
mod tools;
mod videos;
mod warnings;
mod wheel;

pub use notes::open_path;
pub use tools::action_icon;
pub use warnings::Appearance;

use crate::main_window::{MainWindow, Page};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;

impl MainWindow {
    pub fn content(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page_title = |name| title(22., self.text(name));
        let has_report = self.cleanup.as_ref().is_some_and(|cleanup| cleanup.report.is_some());
        let area = div()
            .id(if has_report { "content_with_report" } else { "content" })
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap(px(14.))
            .py(px(28.))
            .pl(px(28.))
            .pr(px(28.))
            .overflow_y_scroll();
        match self.page {
            Page::Home => self.home(area, cx),
            Page::Scan => self.scan_page(area, cx),
            Page::Tools => self.tools_page(area, window, cx),
            Page::Saved => self.saved_page(area, window, cx),
            Page::Cleanup => self.cleanup_page(area, cx),
            Page::Developer if self.developer.shows_use => self.own_use_page(area, cx),
            Page::Developer => self.developer_page(area, cx),
            Page::Performance => self.performance_page(area, window, cx),
            Page::Startup => self.startup_page(area, cx),
            Page::Wheel => self.wheel_page(area, window, cx),
            Page::Theme => self.theme_page(area, window, cx),
            Page::Speed => self.speed_page(area, cx),
            Page::Notes => self.notes_page(area, cx),
            Page::Screenshots => self.screenshots_page(area, cx),
            Page::Recorder => self.recorder_page(area, cx),
            Page::Taskbar => self.taskbar_page(area, cx),
            Page::Videos => self.videos_page(area, cx),
            Page::Editor => self.editor_page(area, window, cx),
            Page::History => area
                .child(page_title("menu.history"))
                .child(self.history(cx)),
            Page::Settings => area
                .child(page_title("menu.general"))
                .child(self.settings(cx))
                .child(self.own_use_card(cx))
                .child(self.plugins(cx))
                .child(self.about()),
        }
    }

    pub fn no_results(&self) -> Div {
        muted(13.).child(self.text("home.no_results"))
    }
}
