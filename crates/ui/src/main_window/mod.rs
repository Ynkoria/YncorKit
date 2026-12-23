mod cleanup;
mod connection;
mod dialog;
mod gallery;
mod header;
mod jobs;
mod menu;
mod notes;
mod notice;
mod plugins;
mod privacy;
mod scan;
mod scene;
mod selection;
mod theme;
mod title_bar;
mod wheel;

pub use cleanup::{Cleaning, Cleanup, Found};
pub use connection::Connection;
pub use dialog::{Approval, Dialog};
pub use gallery::{Gallery, MAX_SHOWN};
pub use jobs::{Job, JobState};
pub use menu::Page;
pub use notice::Notice;
pub use plugins::PluginMessage;
pub use privacy::Secret;
pub use scene::{HEADER_HEIGHT, MENU_WIDTH, TITLE_HEIGHT};
pub use selection::{RecordKey, key};
pub use theme::{ThemeEditor, Tint};
pub use wheel::WheelEditor;

use crate::language::{Translation, searchable};
use crate::settings::{Loaded, Settings};
use crate::style::*;
use crate::text_box::{Changed, TextBox};
use gpui::*;
use jobs::Jobs;
use scan::Scan;
use scene::{menu_background, warm_light};
use selection::Expanded;
use std::sync::Arc;
use yncorkit_notebook::{Day, RemovedNote};
use yncorkit_platform::overlay::transparency_enabled;
use yncorkit_plugins::Plugin;

actions!(main_window, [NextControl, PreviousControl, CloseDialog]);

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("tab", NextControl, None),
        KeyBinding::new("shift-tab", PreviousControl, None),
        KeyBinding::new("escape", CloseDialog, None),
    ]);
}

pub struct MainWindow {
    pub translation: Translation,
    pub settings: Settings,
    pub page: Page,
    pub scan: Scan,
    pub expanded: Option<Expanded>,
    pub show_hidden: bool,
    pub jobs: Jobs,
    pub connection: Option<Connection>,
    pub cleanup: Option<Cleanup>,
    pub cleanings: Vec<Cleaning>,
    pub plugins: Vec<Arc<Plugin>>,
    pub plugin_message: Option<PluginMessage>,
    pub wheel: WheelEditor,
    pub theme: ThemeEditor,
    pub notes: Vec<Day>,
    pub removed_notes: Vec<RemovedNote>,
    pub unreadable_notes: bool,
    pub note_message: Option<&'static str>,
    pub gallery: Gallery,
    notice: Option<Notice>,
    can_save: bool,
    can_be_clear: bool,
    is_clear: bool,
    dialog: Option<Dialog>,
    dialog_focus: FocusHandle,
    revealed: Option<Secret>,
    search: Entity<TextBox>,
    _subscription: Subscription,
}

impl MainWindow {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let Loaded { settings, problem, can_save } = Settings::load();
        let translation = Translation::choose(settings.language.as_deref());
        window.set_window_title(&translation.get("app.name"));
        let hint = translation.get("header.search");
        let search = cx.new(|cx| TextBox::search(hint, cx));
        let _subscription = cx.subscribe(&search, Self::search_changed);
        let notice = problem.map(|name| Notice { text: translation.get(name), is_problem: true });
        use_theme(&settings.theme);
        use_script(translation.selected);
        let theme = ThemeEditor::new(&settings.theme, translation.get("colors.write"), cx);
        let wheel = WheelEditor::new(&settings.wheel, translation.get("wheel.size"), window, cx);
        let mut main_window = Self {
            translation,
            settings,
            page: Page::Home,
            scan: Scan::default(),
            expanded: None,
            show_hidden: false,
            jobs: Jobs::load(),
            connection: None,
            cleanup: None,
            cleanings: Vec::new(),
            plugins: Vec::new(),
            plugin_message: None,
            wheel,
            theme,
            notes: Vec::new(),
            removed_notes: Vec::new(),
            unreadable_notes: false,
            note_message: None,
            gallery: Gallery::default(),
            notice,
            can_save,
            can_be_clear: transparency_enabled(),
            is_clear: transparency_enabled(),
            dialog: None,
            dialog_focus: cx.focus_handle(),
            revealed: None,
            search,
            _subscription,
        };
        main_window.load_plugins();
        main_window.start_scan(cx);
        cx.on_next_frame(window, |this, _, cx| this.apply_wheel(cx));
        main_window
    }

    fn update_clearness(&mut self, window: &Window) {
        let is_clear = self.can_be_clear && glass() > 0.;
        if is_clear != self.is_clear {
            self.is_clear = is_clear;
            window.set_background_appearance(if is_clear {
                WindowBackgroundAppearance::Blurred
            } else {
                WindowBackgroundAppearance::Opaque
            });
        }
    }

    fn search_changed(&mut self, _: Entity<TextBox>, _: &Changed, cx: &mut Context<Self>) {
        if !matches!(self.page, Page::Home | Page::Warnings | Page::Tools | Page::Notes) {
            self.go_to(Page::Home, cx);
        }
        cx.notify();
    }

    pub fn text(&self, name: &str) -> SharedString {
        self.translation.get(name)
    }

    pub fn counted_text(&self, name: &str, count: usize) -> SharedString {
        self.text(name).replace("{count}", &count.to_string()).into()
    }

    pub fn choose_language(&mut self, language: &'static str, cx: &mut Context<Self>) {
        self.translation = Translation::new(language);
        use_script(language);
        self.translation.add_plugins(&self.plugins);
        self.settings.language = Some(language.to_owned());
        self.save_settings(cx);
        self.apply_wheel(cx);
        let hint = self.text("header.search");
        self.search
            .update(cx, |search, cx| search.set_hint(hint, cx));
        cx.notify();
    }

    pub fn matches_search(&self, texts: &[SharedString], cx: &App) -> bool {
        let wanted = searchable(self.search.read(cx).text().trim());
        texts
            .iter()
            .any(|text| searchable(text).contains(&wanted))
    }
}

impl Render for MainWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.update_clearness(window);
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(background(self.is_clear))
            .font(app_font())
            .text_color(rgb(text_color()))
            .on_action(cx.listener(|this, _: &NextControl, window, cx| {
                this.keep_focus_in_dialog(true, window, cx);
            }))
            .on_action(cx.listener(|this, _: &PreviousControl, window, cx| {
                this.keep_focus_in_dialog(false, window, cx);
            }))
            .on_action(cx.listener(|this, _: &CloseDialog, _, cx| this.close_dialog(cx)))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                if let Some(path) = paths.paths().first() {
                    this.open_plugin(path.clone(), window, cx);
                }
            }))
            .relative()
            .child(warm_light())
            .child(self.title_bar(window))
            .child(self.header(cx))
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(menu_background())
                    .child(self.menu(cx)).child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .child(self.content(window, cx))
                        .children(self.notice_bar(cx))
                        .children(self.cleanup_footer(cx)),
                )
                .children(self.dialog_layer(cx)),
            )
    }
}
