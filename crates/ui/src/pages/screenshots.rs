use crate::language::format_size;
use crate::main_window::{MAX_SHOWN, MainWindow};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::notes::open_path;
use yncorkit_notebook::{Screenshot, screenshots_folder};

const CARD: (f32, f32) = (226., 130.);

impl MainWindow {
    pub fn screenshots_page(&self, area: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        let area = area.child(self.private_heading("menu.screenshots", screenshots_folder, cx));
        if self.streaming() {
            return area.child(muted(13.).child(self.text("privacy.hidden_while_streaming")));
        }
        let area = area.children(self.gallery.message.map(|text| self.message_bar(text)));
        let Some(all) = &self.gallery.screenshots else {
            return area;
        };
        if all.is_empty() {
            let name = if self.gallery.is_unreadable { "gallery.unreadable" } else { "notes.no_screenshots" };
            return area.child(muted(13.).child(self.text(name)));
        }
        let size = format_size(&self.translation, all.iter().map(|shot| shot.size).sum());
        let count = self.counted_text("gallery.count", all.len()).replace("{size}", &size);
        let more = (all.len() > MAX_SHOWN)
            .then(|| muted(12.5).child(self.counted_text("gallery.more", MAX_SHOWN)));
        let cards = all.iter().take(MAX_SHOWN).enumerate();
        let cards: Vec<_> = cards.map(|(index, shot)| self.screenshot(shot, index, cx)).collect();
        area.child(muted(13.).child(count))
            .children(more)
            .child(div().flex().flex_wrap().flex_shrink_0().gap(px(14.)).children(cards))
    }

    fn screenshot(&self, shot: &Screenshot, index: usize, cx: &mut Context<Self>) -> Div {
        let (width, height) = CARD;
        let picture = match self.gallery.thumbnails.get(&shot.path) {
            Some(image) => img(image.clone())
                .size_full()
                .object_fit(ObjectFit::Contain)
                .into_any_element(),
            None => icon!("camera").size(px(22.)).text_color(rgb(muted_color())).into_any_element(),
        };
        let path = shot.path.clone();
        let picture = div()
            .id(("open_screenshot", index))
            .role(Role::Button)
            .aria_label(shot.name.clone())
            .tab_index(0)
            .flex()
            .items_center()
            .justify_center()
            .h(px(height))
            .rounded(corner_size(8.))
            .overflow_hidden()
            .border_1()
            .border_color(line_color())
            .bg(shade(0x0c))
            .cursor_pointer()
            .hover(|style| style.border_color(rgb(accent_color())))
            .focus_visible(|style| style.border_color(rgb(accent_color())))
            .child(picture)
            .on_click(cx.listener(move |_, _, _, cx| open_path(path.clone(), cx)));
        let removed = shot.clone();
        let delete = button(("delete", index), ButtonKind::Plain, None, self.text("notes.delete"))
            .on_click(cx.listener(move |this, _, _, cx| this.remove_screenshot(removed.clone(), cx)));
        let name = muted(12.).flex_1().min_w_0().truncate().child(shot.name.clone());
        let details = div().flex().items_center().gap(px(8.)).child(name).child(delete);
        panel()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(8.))
            .w(px(width))
            .p(px(8.))
            .child(picture)
            .child(details)
    }
}
