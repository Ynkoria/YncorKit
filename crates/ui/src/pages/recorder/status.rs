use crate::language::format_size;
use crate::main_window::MainWindow;
use crate::style::*;
use gpui::*;

impl MainWindow {
    pub fn recorder_status(&self) -> Div {
        let free = self.preview.free.map(|free| {
            let text = self.text("video.free_space");
            text.replace("{size}", &format_size(&self.translation, free))
        });
        let hours = self.preview.free.zip(self.settings.tools.video.minute_size());
        let hours = hours.map(|(free, minute)| (free / minute / 60) as usize).filter(|hours| *hours > 0);
        let hours = hours.map(|hours| self.counted_text("video.hours_left", hours).to_string());
        let skipped = self.filming.skipped().map(|count| {
            let name = if self.filming.is_active() { "video.skipped" } else { "video.last_skipped" };
            self.counted_text(name, count as usize).to_string()
        });
        let parts: Vec<_> = [free, hours, skipped].into_iter().flatten().collect();
        muted(12.).flex_shrink_0().child(parts.join(" • "))
    }
}
