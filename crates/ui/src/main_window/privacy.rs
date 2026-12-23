use gpui::*;
use super::{Approval, MainWindow, Page, RecordKey};
use yncorkit_scan::{Finding, Private};

#[derive(Clone, PartialEq)]
pub enum Secret {
    ConnectionDetails,
    Record(RecordKey),
}

impl MainWindow {
    pub fn streaming(&self) -> bool {
        self.settings.streaming_mode
    }

    pub fn is_revealed(&self, secret: &Secret) -> bool {
        !self.streaming() && self.revealed.as_ref() == Some(secret)
    }

    pub fn revealed_text(&self, secret: &Secret, content: &Private) -> Option<SharedString> {
        self.is_revealed(secret)
            .then(|| content.reveal().to_owned().into())
    }

    pub fn finding_text(&self, finding: &Finding, area: &str) -> SharedString {
        let text = self.text(&format!("rule.{}.{area}", finding.name));
        if !text.contains("{subject}") {
            return text;
        }
        let subject = if self.streaming() {
            self.text(&format!("rule.{}.private", finding.name))
        } else {
            finding.subject.reveal().to_owned().into()
        };
        text.replace("{subject}", &subject).into()
    }

    pub fn ask_to_reveal(&mut self, secret: Secret, window: &mut Window, cx: &mut Context<Self>) {
        self.ask_for_approval(Approval::Reveal(secret), window, cx);
    }

    pub fn reveal(&mut self, secret: Secret, cx: &mut Context<Self>) {
        if self.streaming() {
            return;
        }
        if let Secret::Record(_) = secret {
            self.read_windows_message(cx);
        }
        self.revealed = Some(secret);
        cx.notify();
    }

    pub fn hide_secrets(&mut self) {
        self.revealed = None;
        self.dialog = None;
        if let Some(expanded) = &mut self.expanded {
            expanded.windows_message = None;
        }
    }

    pub fn toggle_streaming(&mut self, cx: &mut Context<Self>) {
        self.settings.streaming_mode = !self.settings.streaming_mode;
        self.save_settings(cx);
        self.hide_secrets();
        self.forget_picked_files();
        self.refresh_notes(cx);
    }

    pub fn go_to(&mut self, page: Page, cx: &mut Context<Self>) {
        self.hide_secrets();
        self.leave_theme(page, cx);
        self.page = page;
        self.plugin_message = None;
        self.stop_recording(cx);
        if page == Page::Cleanup {
            self.open_cleanup(cx);
        } else {
            self.leave_cleanup();
        }
        self.refresh_notes(cx);
    }
}
