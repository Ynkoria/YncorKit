mod automation;
mod cleanup;
mod copies;
mod connection;
mod developer;
mod dialog;
mod editor;
mod features;
mod filming;
mod gallery;
mod header;
mod jobs;
mod library;
mod menu;
mod notes;
mod notice;
mod notifications;
mod own_use;
mod performance;
mod plugins;
mod preview;
mod privacy;
mod risk;
mod risk_window;
mod scan;
mod scene;
mod selection;
mod stopwatch;
mod startup;
mod taskbar;
mod theme;
mod title_bar;
mod toolbox;
mod recovery;
mod rescue;
mod replay;
mod bitrate;
mod videos;
mod wheel;

pub use automation::Automation;
pub use cleanup::{Cleaning, Cleanup, Found};
pub use connection::Connection;
pub use developer::{Developer, Dragged, Selection};
pub use dialog::{Approval, Dialog};
pub use editor::{Editor, Tab, Trim, ZOOMS, crop_between, frame_text};
pub use filming::{Filming, KeyChoice, Place};
pub use gallery::{Gallery, MAX_SHOWN};
pub use jobs::{Job, JobState};
pub use library::{Item, Kind, Library, OpenList, RECENT, SavedOrder};
pub use menu::Page;
pub use notice::Notice;
pub use copies::Copies;
pub use stopwatch::{Stopwatch, written};
pub use notifications::{Notifications, Topic};
pub use own_use::{Moment, Monitor, SECONDS};
pub use performance::Performance;
pub use plugins::PluginMessage;
pub use preview::{Preview, RecorderTab};
pub use privacy::Secret;
pub use replay::Replaying;
pub use rescue::{Backups, Rescue, Safety};
pub use scene::{HEADER_HEIGHT, MENU_WIDTH, TITLE_HEIGHT};
pub use selection::{RecordKey, key};
pub use startup::Startup;
pub use taskbar::{BarEditor, Hue};
pub use theme::{ThemeEditor, Tint};
pub use toolbox::{ToolOrder, Toolbox};
pub use videos::{Cover, Videos};
pub use wheel::WheelEditor;

use crate::language::{Translation, searchable};
use crate::latest::Latest;
use crate::safety::guard;
use crate::settings::{Loaded, Settings};
use crate::style::*;
use crate::text_box::{Changed, Submitted, TextBox};
use gpui::*;
use bitrate::BitrateBox;
use jobs::Jobs;
use scan::Scan;
use scene::warm_light;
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
    came_from_above: Option<bool>,
    pub page_turn: usize,
    pub scan: Scan,
    pub expanded: Option<Expanded>,
    pub show_hidden: bool,
    pub shows_all_warnings: bool,
    pub notifications: Notifications,
    pub copies: Copies,
    _copying: Option<Task<()>>,
    pub stopwatch: Stopwatch,
    pub jobs: Jobs,
    pub connection: Option<Connection>,
    _checking: Option<Task<()>>,
    pub cleanup: Option<Cleanup>,
    forgetting_cleanup: Option<Task<()>>,
    pub cleanings: Vec<Cleaning>,
    pub startup: Startup,
    pub performance: Performance,
    pub monitor: Monitor,
    pub developer: Developer,
    pub automation: Automation,
    pub toolbox: Toolbox,
    pub library: Library,
    pub plugins: Vec<Arc<Plugin>>,
    pub plugin_message: Option<PluginMessage>,
    pub wheel: WheelEditor,
    pub theme: ThemeEditor,
    pub bar: BarEditor,
    pub notes: Option<Vec<Day>>,
    pub removed_notes: Vec<RemovedNote>,
    pub unreadable_notes: bool,
    pub note_message: Option<&'static str>,
    pub note_box: Entity<TextBox>,
    _reading_notes: Option<Task<()>>,
    pub gallery: Gallery,
    pub videos: Videos,
    pub filming: Filming,
    pub replay: Replaying,
    pub preview: Preview,
    pub bitrate: BitrateBox,
    pub editor: Option<Editor>,
    notice: Option<Notice>,
    can_save: bool,
    saving: Latest<(), String>,
    can_be_clear: bool,
    is_clear: bool,
    dialog: Option<Dialog>,
    pub backups: Backups,
    pub safety: Safety,
    consent: bool,
    dialog_focus: FocusHandle,
    revealed: Option<Secret>,
    search: Entity<TextBox>,
    _subscription: Subscription,
}

impl MainWindow {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let Loaded { mut settings, problem, can_save } = Settings::load();
        let is_damaged = problem == Some("problem.damaged_settings");
        let safety = Safety::begin(&mut settings, is_damaged);
        let translation = Translation::choose(settings.language.as_deref());
        let hint = translation.get("header.search");
        let search = cx.new(|cx| TextBox::search(hint, cx));
        let _subscription = cx.subscribe(&search, Self::search_changed);
        let notice = problem.map(|name| Notice { text: translation.get(name), is_problem: true });
        settings.sounds.apply();
        use_theme(&settings.theme);
        use_script(translation.selected);
        settings.taskbar.renew(&translation.get("taskbar.old_look"));
        let theme = ThemeEditor::new(&settings.theme, translation.get("colors.write"), cx);
        let bar = BarEditor::new(&settings, &translation, cx);
        let wheel = WheelEditor::new(&settings.wheel, translation.get("wheel.size"), window, cx);
        let written = settings.tools.video.bitrate();
        let bitrate = BitrateBox::new(written, translation.get("video.bitrate"), window, cx);
        let developer = Developer::new(&translation, cx);
        let saving = Latest::default();
        let unfinished = saving.clone();
        App::on_app_quit(cx, move |_| {
            unfinished.finish(notice::write_settings);
            guard::leave();
            async {}
        })
        .detach();
        let example = translation.get("wheel.quick_note_example");
        let note_box = cx.new(|cx| TextBox::writing(example, cx).with_lines());
        cx.subscribe(&note_box, |this, _, _: &Submitted, cx| this.save_note(cx)).detach();
        let mut main_window = Self {
            translation,
            settings,
            page: Page::Home,
            came_from_above: None,
            page_turn: 0,
            scan: Scan::default(),
            expanded: None,
            show_hidden: false,
            shows_all_warnings: false,
            notifications: Notifications::default(),
            copies: Copies::default(),
            _copying: None,
            stopwatch: Stopwatch::default(),
            jobs: Jobs::load(),
            connection: None,
            _checking: None,
            cleanup: None,
            forgetting_cleanup: None,
            cleanings: Vec::new(),
            startup: Startup::default(),
            performance: Performance::default(),
            monitor: Monitor::default(),
            developer,
            automation: Automation::default(),
            toolbox: Toolbox::default(),
            library: Library::default(),
            plugins: Vec::new(),
            plugin_message: None,
            wheel,
            theme,
            bar,
            notes: None,
            removed_notes: Vec::new(),
            unreadable_notes: false,
            note_message: None,
            note_box,
            _reading_notes: None,
            gallery: Gallery::default(),
            videos: Videos::default(),
            filming: Filming::default(),
            replay: Replaying::default(),
            preview: Preview::default(),
            bitrate,
            editor: None,
            notice,
            can_save,
            saving,
            can_be_clear: transparency_enabled(),
            is_clear: transparency_enabled(),
            dialog: None,
            backups: Backups::default(),
            safety,
            consent: false,
            dialog_focus: cx.focus_handle(),
            revealed: None,
            search,
            _subscription,
        };
        cx.on_app_quit(|this, _| {
            this.filming.end_now();
            drop(this.replay.rest());
            this.cancel_export();
            async {}
        })
        .detach();
        main_window.recover_videos(cx);
        cx.background_spawn(async { yncorkit_notebook::forget_replay() }).detach();
        main_window.load_plugins();
        main_window.restart_mods(cx);
        main_window.start_scan(cx);
        cx.on_next_frame(window, |this, _, cx| this.apply_wheel(cx));
        cx.defer_in(window, Self::begin_safely);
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

    fn arriving_page(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let column = || div().flex().flex_col().flex_1().min_h_0();
        let page = column().child(self.content(window, cx));
        let shown = column().overflow_hidden();
        let Some(came_from_above) = self.came_from_above else {
            return shown.child(page);
        };
        let place = ("page", self.page as usize);
        shown.child(arrive_page(place, self.page_turn, came_from_above, page))
    }

    fn search_changed(&mut self, _: Entity<TextBox>, _: &Changed, cx: &mut Context<Self>) {
        if !matches!(self.page, Page::Home | Page::Scan | Page::Tools | Page::Notes | Page::Saved) {
            self.go_to(Page::Home, cx);
        }
        if self.page == Page::Saved && !self.search_text(cx).is_empty() {
            self.change_library(|library| library.shows_all = true, cx);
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
        let example = self.text("wheel.quick_note_example");
        self.note_box.update(cx, |input, cx| input.set_hint(example, cx));
        self.bar.name_hints(&self.translation, cx);
        cx.notify();
    }

    pub fn search_text(&self, cx: &App) -> String {
        self.search.read(cx).text().trim().to_owned()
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
            .on_action(cx.listener(|this, _: &CloseDialog, _, cx| {
                if this.notifications.close() {
                    return cx.notify();
                }
                this.close_dialog(cx);
            }))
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
                    .child(self.menu(window, cx))
                    .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .children(self.safe_bar(cx))
                        .child(self.arriving_page(window, cx))
                        .children(self.notice_bar(cx))
                        .children(self.cleanup_footer(cx))
                        .children(self.tools_footer()),
                )
                .children(self.dialog_layer(cx)),
            )
    }
}
