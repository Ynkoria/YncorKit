use gpui::*;
use super::MainWindow;
use crate::wheel::{Tool, watch_clipboard};
use yncorkit_platform::clipboard;

const MAX_COPIES: usize = 20;
const MAX_LENGTH: usize = 100_000;

#[derive(Default)]
pub struct Copies(Vec<SharedString>);

impl Copies {
    pub fn list(&self) -> &[SharedString] {
        &self.0
    }

    fn add(&mut self, text: String) {
        if text.trim().is_empty() || text.len() > MAX_LENGTH {
            return;
        }
        let text = SharedString::from(text);
        self.0.retain(|known| *known != text);
        self.0.insert(0, text);
        self.0.truncate(MAX_COPIES);
    }
}

impl MainWindow {
    fn keeps_copies(&self) -> bool {
        let wheel = &self.settings.wheel;
        self.settings.tools.clipboard_history
            && wheel.enabled
            && wheel.slices.contains(&Tool::Clipboard)
    }

    pub fn update_copies(&mut self, cx: &mut Context<Self>) {
        let is_on = self.keeps_copies();
        if !is_on {
            self.copies = Copies::default();
        }
        watch_clipboard(is_on, cx);
        cx.notify();
    }

    pub fn remove_copy(&mut self, text: &str, cx: &mut Context<Self>) {
        self.copies.0.retain(|known| known.as_ref() != text);
        cx.notify();
    }

    pub fn clear_copies(&mut self, cx: &mut Context<Self>) {
        self.copies = Copies::default();
        cx.notify();
    }

    pub fn something_copied(&mut self, cx: &mut Context<Self>) {
        let job = cx.background_spawn(async { clipboard::read_text() });
        let earlier = self._copying.take();
        self._copying = Some(cx.spawn(async move |this, cx| {
            if let Some(earlier) = earlier {
                earlier.await;
            }
            if let Some(text) = job.await {
                let _ = this.update(cx, |this, cx| {
                    if this.keeps_copies() {
                        this.copies.add(text);
                        cx.notify();
                    }
                });
            }
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::{Copies, MAX_COPIES, MAX_LENGTH};

    #[test]
    fn the_newest_copy_comes_first_and_is_kept_once() {
        let mut copies = Copies::default();
        for text in ["a", "b", " ", "a"] {
            copies.add(text.to_owned());
        }
        assert_eq!(copies.list(), ["a", "b"]);
        copies.add("x".repeat(MAX_LENGTH + 1));
        assert_eq!(copies.list().len(), 2);
        for number in 0..30 {
            copies.add(number.to_string());
        }
        assert_eq!((copies.list().len(), copies.list()[0].as_ref()), (MAX_COPIES, "29"));
    }
}
