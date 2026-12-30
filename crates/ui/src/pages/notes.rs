use crate::language::format_date;
use crate::main_window::MainWindow;
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use std::path::PathBuf;
use yncorkit_notebook::{Day, Note, notes_folder};
use yncorkit_platform::journal;
use yncorkit_platform::shell;

impl MainWindow {
    pub fn notes_page(&self, area: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        let area = area.child(self.private_heading("menu.notes", notes_folder, cx));
        if self.streaming() {
            return area.child(muted(13.).child(self.text("privacy.hidden_while_streaming")));
        }
        let days: Vec<_> = self.notes.iter().flatten().filter_map(|day| self.day(day, cx)).collect();
        let empty = match (self.notes.as_ref().map(Vec::is_empty), days.is_empty()) {
            (None, _) => None,
            _ if self.unreadable_notes => {
                Some(muted(13.).child(self.text("notes.unreadable")))
            }
            (Some(true), _) => Some(muted(13.).child(self.text("notes.no_notes"))),
            (_, true) => Some(self.no_results()),
            _ => None,
        };
        area.children(self.note_message(cx)).children(empty).children(days)
    }

    pub fn private_heading(
        &self,
        name: &'static str,
        folder: fn() -> std::io::Result<PathBuf>,
        cx: &mut Context<Self>,
    ) -> Div {
        let open = button("open_folder", ButtonKind::Plain, Some(icon!("folder")), self.text("notes.open_folder"))
            .on_click(cx.listener(move |_, _, _, cx| {
                if let Ok(folder) = folder() {
                    open_path(folder, cx);
                }
            }));
        let stays = if name == "menu.videos" { "video.stay_here" } else { "notes.stay_here" };
        let texts = div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(title(22., self.text(name)))
            .child(muted(12.5).child(self.text(stays)));
        div()
            .flex()
            .flex_shrink_0()
            .items_start()
            .justify_between()
            .gap(px(12.))
            .child(texts)
            .child(open)
    }

    pub fn note_message(&self, cx: &mut Context<Self>) -> Option<Div> {
        let undo = (!self.removed_notes.is_empty()).then(|| {
            button("undo", ButtonKind::Plain, None, self.text("notes.undo"))
                .on_click(cx.listener(|this, _, _, cx| this.restore_note(cx)))
        });
        let text = self.note_message.or(undo.is_some().then_some("notes.note_removed"))?;
        Some(self.message_bar(text).children(undo))
    }

    pub fn message_bar(&self, text: &str) -> Div {
        panel()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .px(px(18.))
            .py(px(8.))
            .text_size(font_size(13.5))
            .child(self.text(text))
    }

    fn day(&self, day: &Day, cx: &mut Context<Self>) -> Option<Div> {
        let date = SharedString::from(format_date(&self.translation, &day.date));
        let found = day.notes.iter().filter(|note| {
            self.matches_search(&[note.text.clone().into(), date.clone(), note.time.clone().into()], cx)
        });
        let found: Vec<_> = found.collect();
        if found.is_empty() {
            return None;
        }
        let rows = found.into_iter().enumerate();
        let rows: Vec<_> = rows.map(|(index, note)| self.note(day, note, index, cx)).collect();
        let day = div().flex().flex_col().flex_shrink_0().gap(px(8.));
        Some(day.child(title(14., date)).child(panel().children(rows)))
    }

    fn note(&self, day: &Day, note: &Note, index: usize, cx: &mut Context<Self>) -> Div {
        let id = |name: &str| SharedString::from(format!("{name}-{}-{index}", day.date));
        let text = note.text.clone();
        let copy = button(id("copy"), ButtonKind::Plain, None, self.text("notes.copy")).on_click(
            cx.listener(move |_, _, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
            }),
        );
        let (date, removed) = (day.date.clone(), note.clone());
        let delete = button(id("delete"), ButtonKind::Plain, None, self.text("notes.delete"))
            .on_click(cx.listener(move |this, _, _, cx| this.remove_note(&date, &removed, cx)));
        list_row(index == 0)
            .child(muted(12.5).flex_shrink_0().w(px(40.)).child(note.time.clone()))
            .child(div().flex_1().min_w_0().text_size(font_size(14.)).child(note.text.clone()))
            .child(copy)
            .child(delete)
    }
}

pub fn open_path(path: PathBuf, cx: &App) {
    cx.background_spawn(async move {
        if let Err(error) = shell::open(&path.to_string_lossy(), None) {
            journal::note(format_args!("Could not open a file or folder: {error}"));
        }
    })
    .detach();
}
