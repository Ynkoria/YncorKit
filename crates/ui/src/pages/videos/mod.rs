mod card;

use crate::language::format_size;
use crate::main_window::{MAX_SHOWN, MainWindow};
use crate::style::*;
use gpui::*;
use yncorkit_notebook::videos_folder;

impl MainWindow {
    pub fn videos_page(&self, area: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        let area = area.child(self.private_heading("menu.videos", videos_folder, cx));
        if self.streaming() {
            return area.child(muted(13.).child(self.text("privacy.hidden_while_streaming")));
        }
        let area = area.children(self.videos.message.map(|text| self.message_bar(text)));
        let Some(all) = &self.videos.list else {
            return area;
        };
        if all.is_empty() {
            let name = if self.videos.is_unreadable { "video.unreadable" } else { "video.none" };
            return area.child(muted(13.).child(self.text(name)));
        }
        let size = format_size(&self.translation, all.iter().map(|video| video.size).sum());
        let count = self.counted_text("video.count", all.len()).replace("{size}", &size);
        let more = (all.len() > MAX_SHOWN)
            .then(|| muted(12.5).child(self.counted_text("gallery.more", MAX_SHOWN)));
        let cards = all.iter().take(MAX_SHOWN).enumerate();
        let cards: Vec<_> = cards.map(|(index, video)| self.video(video, index, cx)).collect();
        area.child(muted(13.).child(count))
            .children(more)
            .child(div().flex().flex_wrap().flex_shrink_0().gap(px(12.)).children(cards))
    }
}
