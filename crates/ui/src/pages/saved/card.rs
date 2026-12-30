use crate::feature::Feature;
use crate::language::{format_date, format_size};
use crate::main_window::{Item, Kind, MainWindow, OpenList, written};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::super::notes::open_path;
use super::filters::kind_icon;

const PREVIEW: f32 = 164.;
const LINES: usize = 4;

impl MainWindow {
    pub fn moment_text(&self, item: Item) -> String {
        let (date, time) = item.moment();
        let date = format_date(&self.translation, &date);
        let time: String = time.chars().take(5).collect();
        format!("{date} {time}").trim_end().to_owned()
    }

    fn card_texts(&self, item: Item) -> [SharedString; 2] {
        match item {
            Item::Note(_, note) => {
                let count = note.text.lines().count();
                [self.moment_text(item).into(), self.counted_text("saved.lines", count)]
            }
            _ => [item.title().to_owned().into(), self.saved_details(item)],
        }
    }

    fn saved_details(&self, item: Item) -> SharedString {
        let moment = self.moment_text(item);
        let size = format_size(&self.translation, item.size());
        match item {
            Item::Note(_, note) => {
                let count = self.counted_text("saved.lines", note.text.lines().count());
                format!("{moment} • {count}").into()
            }
            Item::Screenshot(_) => format!("{moment} • {size}").into(),
            Item::Video(video) => match self.videos.covers.get(&video.path) {
                Some(cover) => {
                    let (details, rate) = (&cover.details, cover.details.rate);
                    let height = details.width.min(details.height);
                    format!("{moment} • {size} • {height}p{rate:.0}").into()
                }
                None => format!("{moment} • {size}").into(),
            },
        }
    }

    pub fn saved_card(&self, item: Item, index: usize, cx: &mut Context<Self>) -> Div {
        let kind = item.kind();
        let name = self.text(&format!("saved.{}", kind.name()));
        let top = div()
            .flex()
            .items_center()
            .justify_between()
            .child(badge(highlight_color(), Some(kind_icon(kind)), name))
            .child(self.item_menu(item, index, cx));
        let [heading, details] = self.card_texts(item);
        let texts = div()
            .min_w_0()
            .child(title(13.5, heading).truncate())
            .child(muted(12.).truncate().child(details));
        panel()
            .flex()
            .flex_col()
            .min_w_0()
            .gap(px(11.))
            .p(px(14.))
            .hover(|style| style.border_color(faded(highlight_color(), 0x80)))
            .child(top)
            .child(self.item_preview(item, index, cx))
            .child(texts)
            .child(div().flex().flex_wrap().gap(px(8.)).children(self.item_buttons(item, index, cx)))
    }

    pub fn saved_row(&self, item: Item, index: usize, cx: &mut Context<Self>) -> Div {
        let picture = self.picture_of(item).map_or_else(
            || icon_tile(kind_icon(item.kind()), 40.).into_any_element(),
            |picture| {
                div()
                    .flex_shrink_0()
                    .w(px(64.))
                    .h(px(40.))
                    .rounded(corner_size(6.))
                    .overflow_hidden()
                    .bg(shade(0x0c))
                    .child(img(picture).size_full().object_fit(ObjectFit::Cover))
                    .into_any_element()
            },
        );
        let picture = div().flex().flex_shrink_0().justify_center().w(px(64.)).child(picture);
        let details = format!(
            "{} • {}",
            self.text(&format!("saved.{}", item.kind().name())),
            self.saved_details(item)
        );
        list_row(index == 0)
            .child(picture)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(title(14., item.title().to_owned().into()).truncate())
                    .child(muted(12.5).truncate().child(details)),
            )
            .children(self.item_buttons(item, index, cx))
            .child(self.item_menu(item, index, cx))
    }

    fn picture_of(&self, item: Item) -> Option<std::sync::Arc<RenderImage>> {
        match item {
            Item::Note(..) => None,
            Item::Screenshot(shot) => self.gallery.thumbnails.get(&shot.path).cloned(),
            Item::Video(video) => self.videos.covers.get(&video.path).map(|cover| cover.image.clone()),
        }
    }

    fn item_preview(&self, item: Item, index: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let frame = div()
            .id(("preview", index))
            .role(Role::Button)
            .aria_label(SharedString::from(item.title().to_owned()))
            .tab_index(0)
            .relative()
            .flex()
            .flex_shrink_0()
            .h(px(PREVIEW))
            .rounded(corner_size(9.))
            .overflow_hidden()
            .border_1()
            .border_color(line_color())
            .bg(shade(0x0c))
            .cursor_pointer()
            .hover(|style| style.border_color(rgb(highlight_color())))
            .focus_visible(|style| style.border_color(rgb(accent_color())));
        match item {
            Item::Note(date, note) => {
                let chosen = (date.to_owned(), note.clone());
                frame.child(note_paper(&note.text)).on_click(cx.listener(
                    move |this, _, window, cx| this.write_note(Some(chosen.clone()), window, cx),
                ))
            }
            Item::Screenshot(shot) => {
                let path = shot.path.clone();
                frame
                    .child(self.picture_or_icon(item))
                    .on_click(cx.listener(move |_, _, _, cx| open_path(path.clone(), cx)))
            }
            Item::Video(video) => {
                let path = video.path.clone();
                let length = self.videos.covers.get(&video.path).map(|cover| cover.details.length);
                frame
                    .child(self.picture_or_icon(item))
                    .child(play_mark())
                    .children(length.map(|length| {
                        div()
                            .absolute()
                            .right(px(8.))
                            .bottom(px(8.))
                            .px(px(7.))
                            .py(px(1.))
                            .rounded(corner_size(5.))
                            .bg(faded(surface_color(), 0xd8))
                            .text_size(font_size(12.))
                            .child(written(length, true))
                    }))
                    .on_click(cx.listener(move |_, _, _, cx| open_path(path.clone(), cx)))
            }
        }
    }

    fn picture_or_icon(&self, item: Item) -> AnyElement {
        match self.picture_of(item) {
            Some(picture) => img(picture).size_full().object_fit(ObjectFit::Cover).into_any_element(),
            None => div()
                .flex()
                .size_full()
                .items_center()
                .justify_center()
                .child(kind_icon(item.kind()).size(px(26.)).text_color(rgb(muted_color())))
                .into_any_element(),
        }
    }

    fn item_buttons(&self, item: Item, index: usize, cx: &mut Context<Self>) -> Vec<Stateful<Div>> {
        let plain = |name, icon, text: &str| {
            button((name, index), ButtonKind::Plain, Some(icon), self.text(text))
        };
        match item {
            Item::Note(date, note) => {
                let (text, chosen) = (note.text.clone(), (date.to_owned(), note.clone()));
                vec![
                    plain("edit", icon!("document"), "video.edit").on_click(cx.listener(
                        move |this, _, window, cx| this.write_note(Some(chosen.clone()), window, cx),
                    )),
                    plain("copy", icon!("clipboard"), "notes.copy").on_click(cx.listener(
                        move |_, _, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
                        },
                    )),
                ]
            }
            Item::Screenshot(shot) => {
                let path = shot.path.clone();
                vec![
                    plain("open", icon!("picture"), "tools.open")
                        .on_click(cx.listener(move |_, _, _, cx| open_path(path.clone(), cx))),
                ]
            }
            Item::Video(video) => {
                let path = video.path.clone();
                let play = plain("play", icon!("play"), "media.play")
                    .on_click(cx.listener(move |_, _, _, cx| open_path(path.clone(), cx)));
                let path = video.path.clone();
                let edit = self.has(Feature::Editor).then(|| {
                    plain("edit", icon!("scissors"), "video.edit").on_click(cx.listener(
                        move |this, _, _, cx| this.open_editor(path.clone(), cx),
                    ))
                });
                std::iter::once(play).chain(edit).collect()
            }
        }
    }

    fn item_menu(&self, item: Item, index: usize, cx: &mut Context<Self>) -> Div {
        let is_open = self.library.open_list == Some(OpenList::Item(index));
        let opener = icon_button(("more", index), icon!("more"), self.text("saved.options"))
            .h(px(28.))
            .when(!is_open, |opener| {
                opener.on_click(cx.listener(move |this, _, _, cx| {
                    this.change_library(|library| library.open_list = Some(OpenList::Item(index)), cx);
                }))
            });
        let list = is_open.then(|| {
            self.closing_list("item_options", cx)
                .child(self.show_row(item, cx))
                .child(self.remove_row(item, cx))
        });
        drop_list(opener, list)
    }

    fn show_row(&self, item: Item, cx: &mut Context<Self>) -> Stateful<Div> {
        let folder = match item {
            Item::Note(..) => None,
            Item::Screenshot(shot) => shot.path.parent(),
            Item::Video(video) => video.path.parent(),
        };
        let folder = folder.map(|folder| folder.to_path_buf());
        let name = if folder.is_some() { "notes.open_folder" } else { "saved.show_in_notes" };
        menu_row("show", self.text(name), false).on_click(cx.listener(move |this, _, _, cx| {
            this.library.open_list = None;
            match &folder {
                Some(folder) => open_path(folder.clone(), cx),
                None => this.go_to(Kind::Note.page(), cx),
            }
            cx.notify();
        }))
    }

    fn remove_row(&self, item: Item, cx: &mut Context<Self>) -> Stateful<Div> {
        let row = menu_row("delete", self.text("notes.delete"), false);
        let forget = |this: &mut Self, kind| {
            this.library.open_list = None;
            this.library.changed = Some(kind);
        };
        match item {
            Item::Note(date, note) => {
                let (date, note) = (date.to_owned(), note.clone());
                row.on_click(cx.listener(move |this, _, _, cx| {
                    forget(this, Kind::Note);
                    this.remove_note(&date, &note, cx);
                }))
            }
            Item::Screenshot(shot) => {
                let shot = shot.clone();
                row.on_click(cx.listener(move |this, _, _, cx| {
                    forget(this, Kind::Screenshot);
                    this.remove_screenshot(shot.clone(), cx);
                }))
            }
            Item::Video(video) => {
                let video = video.clone();
                row.on_click(cx.listener(move |this, _, _, cx| {
                    forget(this, Kind::Video);
                    this.remove_video(video.clone(), cx);
                }))
            }
        }
    }
}

fn note_paper(text: &str) -> Div {
    let mut lines = text.lines();
    let first = SharedString::from(lines.next().unwrap_or_default().to_owned());
    let rest: Vec<_> = lines.take(LINES).map(|line| SharedString::from(line.to_owned())).collect();
    let is_alone = rest.is_empty();
    let rest = rest.into_iter().map(|line| {
        let dot = div().mt(px(8.)).size(px(4.)).flex_shrink_0().rounded_full().bg(rgb(highlight_color()));
        muted(12.5).flex().gap(px(8.)).min_w_0().child(dot).child(div().min_w_0().truncate().child(line))
    });
    let mark = icon!("document")
        .absolute()
        .right(px(-10.))
        .bottom(px(-12.))
        .size(px(96.))
        .text_color(faded(highlight_color(), 0x16));
    div()
        .relative()
        .flex()
        .flex_col()
        .size_full()
        .gap(px(5.))
        .p(px(14.))
        .overflow_hidden()
        .bg(blend(160., faded(highlight_color(), 0x1c), faded(highlight_color(), 0x06)))
        .child(mark)
        .child(title(14., first).line_clamp(if is_alone { 5 } else { 1 }))
        .children(rest)
}

fn play_mark() -> Div {
    let circle = div()
        .flex()
        .items_center()
        .justify_center()
        .size(px(46.))
        .rounded_full()
        .border_1()
        .border_color(faded(highlight_color(), 0xd0))
        .bg(faded(surface_color(), 0xc0))
        .shadow(glow(glow_color(), 0x50, 12.))
        .child(icon!("play").size(px(20.)).text_color(rgb(highlight_color())));
    div().absolute().inset_0().flex().items_center().justify_center().child(circle)
}
