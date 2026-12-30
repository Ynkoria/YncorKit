use crate::language::format_size;
use crate::main_window::{Kind, MainWindow, SavedOrder};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::filters::kind_icon;

impl MainWindow {
    pub fn saved_summaries(&self, cx: &mut Context<Self>) -> Div {
        let cards = Kind::ALL.map(|kind| self.saved_summary(kind, cx));
        div().flex().flex_shrink_0().gap(px(14.)).children(cards)
    }

    fn saved_summary(&self, kind: Kind, cx: &mut Context<Self>) -> Stateful<Div> {
        let items = self.sorted_items(&[kind], SavedOrder::Newest);
        let heading = self.text(&format!("menu.{}", kind.name()));
        let last = items.first().map(|item| {
            self.text("saved.last").replace("{time}", &self.moment_text(*item))
        });
        let mut total = self.counted_text("saved.total", items.len()).to_string();
        let size: u64 = items.iter().map(|item| item.size()).sum();
        if size > 0 {
            total = format!("{total} • {}", format_size(&self.translation, size));
        }
        let last = last.unwrap_or_else(|| self.text("saved.empty").to_string());
        panel()
            .id(("summary", kind as usize))
            .role(Role::Button)
            .aria_label(heading.clone())
            .tab_index(0)
            .flex()
            .flex_1()
            .flex_basis(px(0.))
            .min_w_0()
            .items_center()
            .gap(px(13.))
            .p(px(14.))
            .cursor_pointer()
            .hover(|style| style.border_color(faded(highlight_color(), 0x90)))
            .focus_visible(|style| style.border_color(rgb(accent_color())))
            .child(icon_tile(kind_icon(kind), 42.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(2.))
                    .child(title(14.5, heading).truncate())
                    .child(muted(12.).truncate().child(last))
                    .child(muted(12.).truncate().child(total)),
            )
            .child(icon!("closed").size(px(14.)).text_color(rgb(muted_color())))
            .on_click(cx.listener(move |this, _, _, cx| this.go_to(kind.page(), cx)))
    }
}
