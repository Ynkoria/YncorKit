use gpui::*;
use super::{MainWindow, Page};
use yncorkit_notebook::{Note, notes, remove_note, restore_note};

impl MainWindow {
    pub fn refresh_notes(&mut self, cx: &mut Context<Self>) {
        let visible = self.page == Page::Notes && !self.streaming();
        let notes = if visible { notes() } else { Ok(Vec::new()) };
        self.unreadable_notes = notes.is_err();
        self.notes = notes.unwrap_or_default();
        self.refresh_gallery(cx);
        cx.notify();
    }

    pub fn remove_note(&mut self, date: &str, note: &Note, cx: &mut Context<Self>) {
        self.note_message = Some(match remove_note(date, note) {
            Ok(removed) => {
                self.removed_notes.push(removed);
                "notes.note_removed"
            }
            Err(error) => {
                eprintln!("Could not delete the note: {error}");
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
            eprintln!("Could not restore the note: {error}");
            self.removed_notes.push(removed);
            self.note_message = Some("notes.note_failed");
        }
        self.refresh_notes(cx);
    }
}
