use gpui::*;
use super::{Dialog, Kind, MainWindow, Page};
use yncorkit_notebook::{Note, add_note, change_note, notes, remove_note, restore_note};
use yncorkit_platform::journal;

impl MainWindow {
    pub fn refresh_notes(&mut self, cx: &mut Context<Self>) {
        self.refresh_gallery(cx);
        self.refresh_videos(cx);
        cx.notify();
        if !matches!(self.page, Page::Notes | Page::Saved) || self.streaming() {
            self.notes = None;
            self._reading_notes = None;
            return;
        }
        let job = cx.background_spawn(async { notes() });
        self._reading_notes = Some(cx.spawn(async move |this, cx| {
            let notes = job.await;
            let _ = this.update(cx, |this, cx| {
                this.unreadable_notes = notes.is_err();
                this.notes = Some(notes.unwrap_or_default());
                cx.notify();
            });
        }));
    }

    pub fn write_note(
        &mut self,
        note: Option<(String, Note)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = note.as_ref().map(|(_, note)| note.text.clone()).unwrap_or_default();
        self.note_box.update(cx, |input, cx| input.set_text(&text, cx));
        self.open_dialog(Dialog::Note(note), window, cx);
        self.note_box.read(cx).focus.clone().focus(window, cx);
    }

    pub fn save_note(&mut self, cx: &mut Context<Self>) {
        let text = self.note_box.read(cx).text().trim().to_owned();
        let Some(Dialog::Note(note)) = self.dialog.as_ref().filter(|_| !text.is_empty()) else {
            return;
        };
        let result = match note {
            Some((date, note)) => change_note(date, note, &text),
            None => add_note(&text),
        };
        self.library.changed = Some(Kind::Note);
        match result {
            Ok(()) => {
                self.note_message = None;
                self.close_dialog(cx);
            }
            Err(error) => {
                journal::note(format_args!("Could not save the note: {error}"));
                self.show_problem("wheel.note_failed", cx);
            }
        }
        self.refresh_notes(cx);
    }

    pub fn remove_note(&mut self, date: &str, note: &Note, cx: &mut Context<Self>) {
        self.note_message = Some(match remove_note(date, note) {
            Ok(removed) => {
                self.removed_notes.push(removed);
                "notes.note_removed"
            }
            Err(error) => {
                journal::note(format_args!("Could not delete the note: {error}"));
                "notes.note_failed"
            }
        });
        self.refresh_notes(cx);
    }

    pub fn restore_note(&mut self, cx: &mut Context<Self>) {
        let Some(removed) = self.removed_notes.pop() else {
            return;
        };
        self.note_message = None;
        if let Err(error) = restore_note(&removed) {
            journal::note(format_args!("Could not restore the note: {error}"));
            self.removed_notes.push(removed);
            self.note_message = Some("notes.note_failed");
        }
        self.refresh_notes(cx);
    }
}
