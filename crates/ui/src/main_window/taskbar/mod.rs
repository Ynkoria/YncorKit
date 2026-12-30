mod hue;
mod looks;
mod pins;
mod styles;
mod switches;

use super::{MainWindow, Page};
pub use hue::Hue;
use crate::color_chooser::{Chosen, ColorChooser};
use crate::language::{Translation, format_size};
use crate::settings::Settings;
use crate::taskbar::settings::{BarSettings, BarStyle, CornerStyle, Fill, FrameStyle, Held, Part, Pin};
use crate::taskbar::visuals::Group;
use crate::taskbar::visuals::corners::Nook;
use crate::taskbar::{
    BarPreview, DecorPreview, Labels, DecorStills, Half, Look, Stills, Work, apply, is_running, tell,
};
use crate::text_box::{Changed, Submitted, TextBox};
use gpui::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use yncorkit_colors::Color;
use yncorkit_platform::bar::{App as Installed, Screen, running, screens};

const EXAMPLE_SPEED: u64 = 4_404_019;
const SECOND: Duration = Duration::from_secs(1);
const ONE_CHANGE: Duration = Duration::from_millis(900);
const MOST_STEPS: usize = 40;

fn open_apps() -> Vec<(String, String)> {
    let mut apps: Vec<(String, String)> = Vec::new();
    for running in running() {
        let stem = running.program.file_stem().map_or_else(String::new, |stem| stem.to_string_lossy().to_lowercase());
        if !stem.is_empty() && !apps.iter().any(|(known, _)| *known == stem) {
            apps.push((stem, running.window.app.name));
        }
    }
    apps
}

fn labels(bar: &BarSettings, translation: &Translation) -> Labels {
    let fill = bar.style.color.fill;
    let ground = if fill == Fill::Ambience {
        translation.get("taskbar.look.ambience_on")
    } else {
        let name = translation.get(&format!("taskbar.fill.{}", fill.name()));
        format!("{}: {name}", translation.get("taskbar.look.ground")).into()
    };
    Labels {
        song: translation.get("taskbar.example_song"),
        live: translation.get("taskbar.look.preview_at"),
        ground,
        speed: format_size(translation, EXAMPLE_SPEED) + "/s",
        percent: translation.get("system.percent").replace(' ', ""),
    }
}

pub struct BarEditor {
    pub half: Option<Half>,
    pub open: Option<&'static str>,
    pub list: Option<&'static str>,
    pub shows_more: bool,
    pub picked: Option<Hue>,
    pub chooser: Entity<ColorChooser>,
    pub color_text: Entity<TextBox>,
    pub name: Entity<TextBox>,
    pub site: Entity<TextBox>,
    pub app_search: Entity<TextBox>,
    pub apps: Option<Vec<Installed>>,
    pub shows_apps: bool,
    pub shows_tools: bool,
    pub screens: Vec<Screen>,
    pub open_apps: Vec<(String, String)>,
    pub preview: Entity<BarPreview>,
    pub stills: RefCell<Stills>,
    pub group: Option<Group>,
    pub decor: Entity<DecorPreview>,
    pub decor_stills: RefCell<DecorStills>,
    pub nook: Nook,
    pub own: Option<BarStyle>,
    pub left_out: Vec<Part>,
    pub dropped: Vec<Pin>,
    pub adds_pins: bool,
    pub faces: HashMap<String, Option<Arc<RenderImage>>>,
    steps: Vec<BarSettings>,
    changed_at: Option<Instant>,
    _work: Option<Task<()>>,
    _reading: Option<Task<()>>,
    _subscriptions: [Subscription; 5],
}

impl BarEditor {
    pub fn new(settings: &Settings, translation: &Translation, cx: &mut Context<MainWindow>) -> Self {
        let bar = &settings.taskbar;
        let color = Color::from(bar.style.color.first);
        let chooser = cx.new(|_| ColorChooser::new(color, 130., 14.));
        let mut write = |name: &str| {
            let hint = translation.get(name);
            cx.new(|cx| TextBox::writing(hint, cx).compact())
        };
        let color_text = write("colors.write");
        let (name, site) = (write("taskbar.style_name"), write("taskbar.site_hint"));
        let app_search = write("taskbar.search_apps");
        let labels = labels(bar, translation);
        let preview = cx.new(|_| BarPreview::new(bar.style.clone(), bar.pins.clone(), labels));
        let decor = cx.new(|_| DecorPreview::new(bar.corners.clone(), bar.frame.clone()));
        let _subscriptions = [
            cx.subscribe(&chooser, |this, _, chosen: &Chosen, cx| this.color_chosen(chosen.0, true, cx)),
            cx.subscribe(&color_text, |this, input, _: &Changed, cx| {
                if let Some(color) = Color::parse(input.read(cx).text()) {
                    this.color_chosen(color, false, cx);
                }
            }),
            cx.subscribe(&name, |this, _, _: &Submitted, cx| this.save_bar_style(cx)),
            cx.subscribe(&site, |this, _, _: &Submitted, cx| this.pin_site(cx)),
            cx.subscribe(&app_search, |_, _, _: &Changed, cx| cx.notify()),
        ];
        Self {
            half: None,
            open: None,
            list: None,
            shows_more: false,
            picked: None,
            chooser,
            color_text,
            name,
            site,
            app_search,
            apps: None,
            shows_apps: false,
            shows_tools: false,
            screens: Vec::new(),
            open_apps: Vec::new(),
            preview,
            stills: RefCell::default(),
            group: None,
            decor,
            decor_stills: RefCell::default(),
            nook: Nook::TopLeft,
            own: None,
            left_out: Vec::new(),
            dropped: Vec::new(),
            adds_pins: false,
            faces: HashMap::new(),
            steps: Vec::new(),
            changed_at: None,
            _work: None,
            _reading: None,
            _subscriptions,
        }
    }

    pub fn name_hints(&self, translation: &Translation, cx: &mut Context<MainWindow>) {
        for (input, name) in [
            (&self.color_text, "colors.write"),
            (&self.name, "taskbar.style_name"),
            (&self.site, "taskbar.site_hint"),
            (&self.app_search, "taskbar.search_apps"),
        ] {
            let hint = translation.get(name);
            input.update(cx, |input, cx| input.set_hint(hint, cx));
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.steps.is_empty()
    }
}

impl MainWindow {
    pub fn update_bar(&mut self, cx: &mut Context<Self>) {
        let bar = &self.settings.taskbar;
        let look = bar.is_wanted().then(|| Look {
            settings: BarSettings { saved: Vec::new(), colors: Vec::new(), ..bar.clone() },
            theme: self.settings.theme.clone(),
            language: self.translation.selected.to_owned(),
            is_streaming: self.streaming(),
        });
        let is_on = bar.enabled && bar.is_wanted();
        let (corners, frame) = (bar.corners.clone(), bar.frame.clone());
        let (style, pins) = (bar.style.clone(), bar.pins.clone());
        let labels = labels(bar, &self.translation);
        self.bar.preview.update(cx, |preview, cx| preview.show(style, pins, labels, cx));
        self.bar.decor.update(cx, |decor, cx| decor.show(corners, frame, cx));
        cx.defer(move |cx| apply(look, cx));
        self.follow_work(is_on, cx);
    }

    fn follow_work(&mut self, is_on: bool, cx: &mut Context<Self>) {
        if !is_on {
            self.bar._work = None;
            return;
        }
        if self.bar._work.is_some() {
            return;
        }
        self.bar._work = Some(cx.spawn(async move |this, cx| {
            let mut told = None;
            loop {
                let is_there = this.update(cx, |this, cx| {
                    let (filming, watch) = (&this.filming, &this.stopwatch);
                    let work = Work {
                        film: filming.is_active().then(|| filming.length().as_secs()),
                        is_paused: filming.is_paused(),
                        stopwatch: watch.is_running().then(|| watch.total().as_secs()),
                    };
                    if !is_running(cx) {
                        told = None;
                    } else if told != Some(work) {
                        told = Some(work);
                        tell(work, cx);
                    }
                });
                if is_there.is_err() {
                    return;
                }
                cx.background_executor().timer(SECOND).await;
            }
        }));
    }

    pub fn change_bar(&mut self, change: impl FnOnce(&mut BarSettings), cx: &mut Context<Self>) {
        let old = self.settings.taskbar.clone();
        change(&mut self.settings.taskbar);
        if self.settings.taskbar == old {
            return;
        }
        let is_same_change = self.bar.changed_at.is_some_and(|at| at.elapsed() < ONE_CHANGE);
        if !is_same_change {
            self.bar.steps.push(old);
            if self.bar.steps.len() > MOST_STEPS {
                self.bar.steps.remove(0);
            }
        }
        self.bar.changed_at = Some(Instant::now());
        self.bar_changed(cx);
    }

    pub fn change_style(&mut self, change: impl FnOnce(&mut BarStyle), cx: &mut Context<Self>) {
        self.change_held(change, cx);
    }

    pub fn change_held<S: Held>(&mut self, change: impl FnOnce(&mut S), cx: &mut Context<Self>) {
        self.change_bar(|bar| change(S::change(bar)), cx);
    }

    fn bar_changed(&mut self, cx: &mut Context<Self>) {
        self.save_settings(cx);
        self.update_bar(cx);
        if self.page == Page::Taskbar {
            self.read_faces(cx);
        }
        cx.notify();
    }

    pub fn undo_bar(&mut self, cx: &mut Context<Self>) {
        if let Some(old) = self.bar.steps.pop() {
            let used = &self.settings.taskbar;
            let (enabled, hides_windows) = (used.enabled, used.hides_windows);
            let (corners, frame) = (used.corners.enabled, used.frame.enabled);
            self.settings.taskbar = BarSettings { enabled, hides_windows, ..old };
            (self.settings.taskbar.corners.enabled, self.settings.taskbar.frame.enabled) = (corners, frame);
            self.bar.changed_at = None;
            self.show_picked(cx);
            self.bar_changed(cx);
        }
    }

    pub fn look_at_bar(&mut self, page: Page, cx: &mut Context<Self>) {
        let is_seen = page == Page::Taskbar;
        self.play_previews(is_seen, cx);
        if is_seen {
            self.bar.screens = screens();
            self.read_open_apps(cx);
            self.read_faces(cx);
        } else {
            (self.bar.apps, self.bar.shows_apps, self.bar._reading) = (None, false, None);
            self.forget_faces(cx);
        }
    }

    fn read_open_apps(&mut self, cx: &mut Context<Self>) {
        let job = cx.background_spawn(async { open_apps() });
        cx.spawn(async move |this, cx| {
            let apps = job.await;
            let _ = this.update(cx, |this, cx| {
                this.bar.open_apps = apps;
                cx.notify();
            });
        })
        .detach();
    }

    pub fn reset_bar(&mut self, cx: &mut Context<Self>) {
        match self.bar.half {
            None => self.use_style(BarStyle::default(), cx),
            Some(Half::Corners) => self.change_held(
                |style: &mut CornerStyle| *style = CornerStyle { enabled: style.enabled, ..CornerStyle::default() },
                cx,
            ),
            Some(Half::Frame) => self.change_held(
                |style: &mut FrameStyle| *style = FrameStyle { enabled: style.enabled, ..FrameStyle::default() },
                cx,
            ),
        }
    }

    pub fn open_half(&mut self, half: Option<Half>, cx: &mut Context<Self>) {
        if self.bar.half != half {
            (self.bar.half, self.bar.open) = (half, None);
            self.close_picked();
        }
        self.play_previews(true, cx);
        cx.notify();
    }

    pub fn open_section(&mut self, id: &'static str, cx: &mut Context<Self>) {
        self.bar.open = (self.bar.open != Some(id)).then_some(id);
        self.close_picked();
        cx.notify();
    }

    fn close_picked(&mut self) {
        (self.bar.picked, self.bar.list, self.bar.shows_more) = (None, None, false);
    }

    fn play_previews(&mut self, is_seen: bool, cx: &mut Context<Self>) {
        let half = self.bar.half.filter(|_| is_seen);
        self.bar.preview.update(cx, |preview, cx| preview.play(is_seen && half.is_none(), cx));
        self.bar.decor.update(cx, |decor, cx| decor.play(half, cx));
    }
}
