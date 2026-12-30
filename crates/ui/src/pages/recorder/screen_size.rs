use crate::main_window::MainWindow;
use crate::style::*;
use gpui::*;
use yncorkit_platform::screen;
use yncorkit_video::{Level, fit};

impl MainWindow {
    pub fn smaller_screen(&self) -> Option<(u32, u32)> {
        let level = self.settings.tools.video.level;
        if level != Level::P1440 {
            return None;
        }
        let [_, _, width, height] = screen::monitor(screen::pointer()).ok()?;
        let (width, height) = (width.unsigned_abs(), height.unsigned_abs());
        (!level.is_filled_by(width, height)).then(|| fit(width, height, level))
    }

    pub fn smaller_screen_note(&self) -> Option<Div> {
        let size = self.smaller_screen()?;
        let text = self.text("video.smaller_screen").replace("{size}", &size_text(size));
        Some(muted(12.).child(text))
    }
}

pub fn size_text((width, height): (u32, u32)) -> String {
    format!("{width} x {height}")
}
