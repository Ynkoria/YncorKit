use crate::language::ProblemText;
use crate::module::Module;
use gpui::*;
use super::{Approval, Library, MainWindow, Page, RecordKey};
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

    pub fn finding_text(&self, finding: &Finding, area: fn(&ProblemText) -> &SharedString) -> SharedString {
        let problem = self.translation.problem(&finding.name);
        let text = area(&problem).clone();
        if !text.contains("{subject}") {
            return text;
        }
        let subject = if self.streaming() {
            problem.private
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
        self.update_bar(cx);
        self.forget_picked_files();
        self.refresh_notes(cx);
    }

    pub fn go_to(&mut self, page: Page, cx: &mut Context<Self>) {
        let page = match page {
            page if self.is_offered(page) => page,
            page if Module::of_page(page).is_some() => Page::Tools,
            _ => Page::Settings,
        };
        self.hide_secrets();
        self.shows_all_warnings = false;
        self.leave_theme(page, cx);
        if self.page != page {
            self.came_from_above = Some(page.is_below(self.page));
            self.toolbox.forget_filters();
            self.library = Library::default();
            self.gallery.message = None;
            if matches!(self.page, Page::Videos | Page::Recorder) {
                self.videos.message = None;
            }
        }
        self.page = page;
        self.plugin_message = None;
        self.stop_recording(cx);
        if page == Page::Cleanup {
            self.open_cleanup(cx);
        } else {
            self.leave_cleanup();
        }
        if page == Page::Tools {
            self.refresh_tools(cx);
        }
        if page == Page::Startup {
            self.read_startup(cx);
        }
        if page == Page::Developer {
            self.open_developer(cx);
        }
        self.look_at_bar(page, cx);
        if page == Page::Performance {
            self.measure_performance(cx);
        }
        self.update_monitor(cx);
        self.refresh_notes(cx);
    }
}
