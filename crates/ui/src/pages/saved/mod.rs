mod card;
mod filters;
mod summary;

use super::notes::open_path;
use super::tools::columns;
use crate::main_window::{Item, Kind, MAX_SHOWN, MainWindow, OpenList, Page, RECENT, SavedOrder};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;

impl MainWindow {
    pub fn saved_page(
        &self,
        area: Stateful<Div>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let area = area.child(self.saved_heading(cx));
        if self.streaming() {
            return area.child(muted(13.).child(self.text("privacy.hidden_while_streaming")));
        }
        let area = area.child(self.saved_filters(cx)).children(self.saved_message(cx));
        if !self.is_library_read() {
            return area;
        }
        let library = &self.library;
        let kinds = library.kind.map_or(Kind::ALL.to_vec(), |kind| vec![kind]);
        let is_whole = library.shows_all || library.kind.is_some() || !self.search_text(cx).is_empty();
        let mut items = self.sorted_items(&kinds, library.order);
        items.retain(|item| self.matches_search(&[item.text().to_owned().into()], cx));
        let columns = columns(window);
        let as_list = self.settings.saved_as_list;
        let limit = match (is_whole, as_list) {
            (true, _) => MAX_SHOWN,
            (_, true) => RECENT,
            _ if columns == 3 => 3,
            _ => 4,
        };
        let rest = (items.len() > MAX_SHOWN && is_whole)
            .then(|| muted(12.5).child(self.counted_text("saved.more", MAX_SHOWN)));
        let has_more = items.len() > limit;
        items.truncate(limit);
        area.child(self.saved_section(has_more, is_whole, cx))
            .children(rest)
            .child(if items.is_empty() {
                self.nothing_saved(cx)
            } else if as_list {
                self.saved_list(&items, cx)
            } else {
                self.saved_grid(&items, columns, cx)
            })
            .when(!is_whole, |area| area.child(self.saved_summaries(cx)))
    }

    fn saved_heading(&self, cx: &mut Context<Self>) -> Div {
        let details = self.text("saved.description");
        if self.streaming() {
            return page_heading(self.text("menu.saved"), details, div());
        }
        let open = button("open_folder", ButtonKind::Plain, Some(icon!("folder")), self.text("notes.open_folder"))
            .on_click(cx.listener(|this, _, _, cx| {
                if let Some(folder) = this.saved_folder() {
                    open_path(folder, cx);
                }
            }));
        let again = button("refresh", ButtonKind::Plain, Some(icon!("refresh")), self.text("startup.again"))
            .on_click(cx.listener(|this, _, _, cx| this.refresh_notes(cx)));
        let buttons = div().child(open).child(self.new_button(cx)).child(again);
        page_heading(self.text("menu.saved"), details, buttons)
    }

    fn new_button(&self, cx: &mut Context<Self>) -> Div {
        let is_open = self.library.open_list == Some(OpenList::New);
        let opener = button("new", ButtonKind::Primary, Some(icon!("plus")), self.text("wheel.add_slice"))
            .when(!is_open, |opener| {
                opener.on_click(cx.listener(|this, _, _, cx| {
                    this.change_library(|library| library.open_list = Some(OpenList::New), cx);
                }))
            });
        let list = is_open.then(|| {
            let rows = Kind::ALL.map(|kind| {
                let name = format!("new_{}", kind.name());
                let text = self.text(&format!("saved.{name}"));
                menu_row(SharedString::from(name), text, false).on_click(cx.listener(
                    move |this, _, window, cx| {
                        this.library.open_list = None;
                        match kind {
                            Kind::Note => this.write_note(None, window, cx),
                            Kind::Screenshot => {
                                this.library.changed = Some(Kind::Video);
                                this.save_frame(cx);
                            }
                            Kind::Video => this.go_to(Page::Recorder, cx),
                        }
                    },
                ))
            });
            self.closing_list("new_items", cx).children(rows)
        });
        drop_list(opener, list)
    }

    fn closing_list(&self, id: &'static str, cx: &mut Context<Self>) -> Stateful<Div> {
        menu_list(id).on_mouse_down_out(cx.listener(|this, _, _, cx| {
            this.change_library(|library| library.open_list = None, cx);
        }))
    }

    fn saved_section(&self, has_more: bool, is_whole: bool, cx: &mut Context<Self>) -> Div {
        let name = match (self.library.kind, self.library.order) {
            (Some(kind), _) => format!("menu.{}", kind.name()),
            (_, SavedOrder::Newest) => "saved.recent".to_owned(),
            _ => "saved.everything".to_owned(),
        };
        let can_close = self.library.shows_all && self.library.kind.is_none();
        let link = (can_close || (has_more && !is_whole)).then(|| {
            let text = if can_close { "home.see_less" } else { "home.see_all" };
            link("see_all", self.text(text)).on_click(cx.listener(|this, _, _, cx| {
                this.change_library(|library| library.shows_all = !library.shows_all, cx);
            }))
        });
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_between()
            .child(title(16., self.text(&name)))
            .children(link)
    }

    fn nothing_saved(&self, cx: &App) -> Div {
        let is_searching = !self.search_text(cx).is_empty();
        let name = if is_searching { "home.no_results" } else { "saved.nothing" };
        panel()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(14.))
            .p(px(20.))
            .child(icon_tile(icon!("bookmark"), 40.))
            .child(muted(13.5).child(self.text(name)))
    }

    fn saved_message(&self, cx: &mut Context<Self>) -> Option<Div> {
        match self.library.changed? {
            Kind::Note => self.note_message(cx),
            Kind::Screenshot => self.gallery.message.map(|text| self.message_bar(text)),
            Kind::Video => self.videos.message.map(|text| self.message_bar(text)),
        }
    }

    fn saved_grid(&self, items: &[Item], columns: usize, cx: &mut Context<Self>) -> Div {
        let cards: Vec<_> =
            items.iter().enumerate().map(|(index, item)| self.saved_card(*item, index, cx)).collect();
        div().grid().grid_cols(columns as u16).flex_shrink_0().gap(px(14.)).children(cards)
    }

    fn saved_list(&self, items: &[Item], cx: &mut Context<Self>) -> Div {
        let rows: Vec<_> =
            items.iter().enumerate().map(|(index, item)| self.saved_row(*item, index, cx)).collect();
        panel().flex_shrink_0().children(rows)
    }
}
