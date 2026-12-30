use gpui::*;
use std::path::{Path, PathBuf};
use std::time::Duration;
use super::MainWindow;
use crate::feature::Feature;
use super::recovery::{mend_sounds, recover};
use crate::pages::open_path;
use crate::sounds::{Quiet, play_result};
use crate::wheel::{Target, hide_main, notify, open_area, open_video_bar};
use yncorkit_notebook::{forget_video, keep_video, new_recording};
use yncorkit_platform::journal;
use yncorkit_platform::screen;
use yncorkit_platform::shortcut::{ScreenPoint, Shortcut};
use yncorkit_platform::shown_app::{ShownApp, shown_app, shown_window};
use yncorkit_platform::windows_list::{OpenWindow, bring_forward, find_window, place_of};
use yncorkit_recorder::{Order, Recorder, State};
use yncorkit_video::{Area, SoundKind, repack};

const LOOK: Duration = Duration::from_millis(500);
const SHOWN: Duration = Duration::from_secs(10);
const HIDING: Duration = Duration::from_millis(250);
const SECOND: Duration = Duration::from_secs(1);
const SMALLEST: i32 = 64;

#[derive(Clone, Copy, PartialEq)]
pub enum KeyChoice {
    Record,
    Pause,
    Replay,
}

#[derive(Clone, Copy)]
pub enum Place {
    Screen,
    Window,
    Area(Area),
}

enum Beginning {
    Tried(yncorkit_video::Result<Recorder>, Option<ShownApp>),
    WindowMissing,
}

#[derive(Default)]
pub struct Filming {
    recorder: Option<Recorder>,
    path: PathBuf,
    wants_microphone: bool,
    is_busy: bool,
    is_finishing: bool,
    hides_bar: bool,
    skipped: Option<u64>,
    pub key: Option<Shortcut>,
    pub taken: Option<Shortcut>,
    pub pause_key: Option<Shortcut>,
    pub replay_key: Option<Shortcut>,
    pub choosing: Option<KeyChoice>,
    counting: Option<u32>,
    _counting: Option<Task<()>>,
    wants_only_app: bool,
    wants_mixer: bool,
    app: Option<ShownApp>,
    pub window: Option<OpenWindow>,
    finished: Option<PathBuf>,
    quiet: Option<Quiet>,
    _looking: Option<Task<()>>,
    _closing: Option<Task<()>>,
}

impl Filming {
    pub fn is_active(&self) -> bool {
        self.recorder.is_some()
    }

    pub fn is_busy(&self) -> bool {
        self.is_busy
    }

    pub fn is_working(&self) -> bool {
        self.is_active() || self.is_busy || self.counting.is_some()
    }

    pub fn needs_bar(&self) -> bool {
        let is_used = self.is_active() || self.is_finishing || self.finished.is_some();
        self.counting.is_some() || is_used && !self.hides_bar
    }

    pub fn counting(&self) -> Option<u32> {
        self.counting
    }

    pub fn level(&self, kind: SoundKind) -> f32 {
        self.recorder.as_ref().map_or(0., |recorder| recorder.level(kind))
    }

    pub fn finished(&self) -> Option<&PathBuf> {
        self.finished.as_ref()
    }

    pub fn is_paused(&self) -> bool {
        self.recorder.as_ref().is_some_and(Recorder::is_paused)
    }

    pub fn lacks_microphone(&self) -> bool {
        self.wants_microphone && self.recorder.as_ref().is_some_and(|recorder| !recorder.has_microphone)
    }

    fn app_note(&self) -> Option<&'static str> {
        let recorder = self.recorder.as_ref().filter(|_| self.wants_only_app || self.wants_mixer)?;
        if self.wants_mixer {
            return (!recorder.has_only_app).then_some("video.app_sound_missing");
        }
        Some(match &self.app {
            Some(_) if recorder.has_only_app => "video.app_sound",
            Some(_) => "video.app_sound_missing",
            None => "video.no_app",
        })
    }

    pub fn length(&self) -> Duration {
        self.recorder.as_ref().map_or(Duration::ZERO, Recorder::position)
    }

    pub fn skipped(&self) -> Option<u64> {
        self.recorder.as_ref().map(Recorder::skipped).or(self.skipped)
    }

    pub fn toggle_pause(&mut self) {
        if let Some(recorder) = &self.recorder {
            recorder.pause(!recorder.is_paused());
        }
    }

    pub fn end_now(&mut self) {
        if let Some(recorder) = self.recorder.take() {
            let _ = keep(recorder, &self.path, true);
        }
    }
}

fn keep(recorder: Recorder, path: &Path, is_leaving: bool) -> Result<(State, PathBuf), String> {
    let codec = recorder.codec;
    let state = recorder.stop();
    if let State::Failed(problem) = &state {
        return recover(path).map(|kept| (state.clone(), kept)).ok_or_else(|| problem.clone());
    }
    if !is_leaving {
        if codec.survives_cuts() {
            let _ = repack(path);
        }
        let _ = mend_sounds(path);
    }
    keep_video(path).map(|kept| (state, kept)).map_err(|error| error.to_string())
}

impl MainWindow {
    pub fn record_chosen(&mut self, returns: bool, cx: &mut Context<Self>) {
        match self.settings.tools.video.target {
            Target::Screen => self.start_video(Place::Screen, cx),
            Target::Window => self.start_video(Place::Window, cx),
            Target::Area => self.choose_video_area(returns, cx),
        }
    }

    pub fn choose_video_area(&mut self, returns: bool, cx: &mut Context<Self>) {
        if self.can_record() && !self.refuses_in_safe_mode(cx) {
            hide_main(cx);
            let main = cx.entity();
            cx.defer(move |cx| open_area(&main, returns, cx));
        }
    }

    fn can_record(&self) -> bool {
        !self.filming.is_working() && self.has(Feature::Recorder)
    }

    pub fn start_video(&mut self, place: Place, cx: &mut Context<Self>) {
        if !self.can_record() || self.refuses_in_safe_mode(cx) {
            return;
        }
        let Ok(screen) = screen::monitor(screen::pointer()) else {
            return self.video_failed(cx);
        };
        self.filming.finished = None;
        let seconds = self.settings.tools.video.countdown();
        if seconds == 0 {
            return self.film(place, screen, cx);
        }
        hide_main(cx);
        self.filming.counting = Some(seconds);
        self.filming._counting = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(SECOND).await;
                let left = this.update(cx, |this, cx| {
                    let left = this.filming.counting.map_or(0, |left| left.saturating_sub(1));
                    this.filming.counting = Some(left).filter(|left| *left > 0);
                    if left == 0 {
                        this.film(place, screen, cx);
                    }
                    cx.notify();
                    left
                });
                if left.unwrap_or(0) == 0 {
                    return;
                }
            }
        }));
        open_video_bar(&cx.entity(), 0, cx);
        cx.notify();
    }

    pub fn cancel_countdown(&mut self, cx: &mut Context<Self>) {
        self.filming.counting = None;
        self.filming._counting = None;
        cx.notify();
    }

    fn film(&mut self, place: Place, screen: [i32; 4], cx: &mut Context<Self>) {
        let Ok(path) = new_recording() else {
            return self.video_failed(cx);
        };
        self.filming.is_busy = true;
        self.filming.path = path.clone();
        let replay = self.replay.rest();
        let options = self.settings.tools.video.clone();
        self.filming.hides_bar = !options.shows_bar && options.shortcut;
        self.filming.wants_microphone = options.microphone;
        self.filming.wants_only_app = options.sound && options.only_app && !options.mixer;
        self.filming.wants_mixer = options.sound && options.mixer;
        self.filming.quiet = options.sound.then(Quiet::keep);
        let chosen = options.window_app.clone().filter(|_| matches!(place, Place::Window));
        let chosen = chosen.map(|app| (self.filming.window.clone(), app));
        let wants_only_app = self.filming.wants_only_app;
        let is_hiding = hide_main(cx);
        let timer = cx.background_executor().clone();
        let job = cx.background_spawn(async move {
            if is_hiding {
                timer.timer(HIDING).await;
            }
            let window = match chosen.map(|(window, app)| find_window(window.as_ref(), &app)) {
                Some(None) => return Beginning::WindowMissing,
                found => found.flatten(),
            };
            if let Some(window) = &window {
                bring_forward(window.handle);
                timer.timer(HIDING).await;
            }
            screen::wait_for_redraw();
            let area = match place {
                Place::Window if window.is_some() => {
                    window.as_ref().and_then(|window| screen_of(window.handle)).unwrap_or(screen)
                }
                Place::Screen => screen,
                Place::Window => shown_window(screen).filter(is_large).unwrap_or(screen),
                Place::Area(Area { left, top, width, height }) => {
                    [left, top, width as i32, height as i32]
                }
            };
            let app = wants_only_app.then(|| match &window {
                Some(window) => Some(window.app.clone()),
                None => shown_app(area),
            });
            let app = app.flatten();
            drop(replay);
            let process = app.as_ref().map(|app| app.process);
            let order = options.order(path, whole(area), process);
            let window = window.map(|window| window.handle);
            Beginning::Tried(Recorder::start(Order { window, ..order }), app)
        });
        cx.spawn(async move |this, cx| {
            let beginning = job.await;
            let _ = this.update(cx, |this, cx| match beginning {
                Beginning::Tried(started, app) => {
                    this.filming.app = app;
                    this.video_started(started, cx);
                }
                Beginning::WindowMissing => this.window_missing(cx),
            });
        })
        .detach();
        cx.notify();
    }

    fn video_started(
        &mut self,
        started: yncorkit_video::Result<Recorder>,
        cx: &mut Context<Self>,
    ) {
        self.filming.is_busy = false;
        match started {
            Ok(recorder) => {
                if recorder.has_only_app {
                    self.filming.quiet = None;
                }
                self.filming.recorder = Some(recorder);
                self.filming._looking = Some(look(cx));
                self.update_video_keys(cx);
                if !self.filming.hides_bar {
                    open_video_bar(&cx.entity(), self.video_notes().len(), cx);
                }
            }
            Err(error) => {
                self.filming.quiet = None;
                journal::note(format_args!("Could not record the screen: {error}"));
                forget_video(&self.filming.path);
                self.video_failed(cx);
                self.wake_replay(cx);
            }
        }
        cx.notify();
    }

    fn window_missing(&mut self, cx: &mut Context<Self>) {
        self.filming.quiet = None;
        self.filming.is_busy = false;
        forget_video(&self.filming.path);
        notify(&self.text("menu.videos"), &self.text("video.window_missing"), cx);
        self.show_problem("video.window_missing", cx);
        self.wake_replay(cx);
    }

    pub fn video_notes(&self) -> Vec<SharedString> {
        let microphone = self.filming.lacks_microphone().then_some("video.no_microphone");
        let name = self.filming.app.as_ref().filter(|_| !self.streaming()).map(|app| &app.name);
        let sound = self.filming.app_note().map(|note| match (note, name) {
            ("video.app_sound", None) => self.text("video.only_app"),
            (note, name) => {
                self.text(note).replace("{app}", name.map_or("", String::as_str)).into()
            }
        });
        sound.into_iter().chain(microphone.map(|note| self.text(note))).collect()
    }

    pub fn finish_video(&mut self, cx: &mut Context<Self>) {
        self.filming.skipped = self.filming.skipped();
        let Some(recorder) = self.filming.recorder.take() else {
            return;
        };
        self.filming.is_busy = true;
        self.filming.is_finishing = true;
        self.filming._looking = None;
        self.update_video_keys(cx);
        let path = self.filming.path.clone();
        let job = cx.background_spawn(async move { keep(recorder, &path, false) });
        cx.spawn(async move |this, cx| {
            let result = job.await;
            let _ = this.update(cx, |this, cx| {
                this.filming.is_busy = false;
                this.filming.is_finishing = false;
                this.filming.quiet = None;
                match result {
                    Ok((State::DiskFull, path)) => this.video_kept("video.disk_full", path, cx),
                    Ok((State::WindowClosed, path)) => this.video_kept("video.window_closed", path, cx),
                    Ok((State::Failed(problem), path)) => {
                        journal::note(format_args!("The recording was cut short: {problem}"));
                        this.video_kept("video.cut_short", path, cx);
                    }
                    Ok((_, path)) => this.video_kept("video.saved", path, cx),
                    Err(problem) => {
                        journal::note(format_args!("Could not save the video: {problem}"));
                        this.video_failed(cx);
                    }
                }
                this.wake_replay(cx);
            });
        })
        .detach();
        cx.notify();
    }

    fn video_kept(&mut self, text: &'static str, path: PathBuf, cx: &mut Context<Self>) {
        self.videos.message = Some(text);
        play_result(!matches!(text, "video.saved" | "video.window_closed"));
        if text != "video.saved" || self.filming.hides_bar {
            notify(&self.text("menu.videos"), &self.text(text), cx);
        }
        if self.settings.tools.video.opens_folder
            && let Some(folder) = path.parent()
        {
            open_path(folder.to_owned(), cx);
        }
        self.filming.finished = Some(path);
        self.filming._closing = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SHOWN).await;
            let _ = this.update(cx, Self::leave_finished);
        }));
        self.refresh_notes(cx);
    }

    pub fn leave_finished(&mut self, cx: &mut Context<Self>) {
        self.filming.finished = None;
        cx.notify();
    }

    fn video_failed(&mut self, cx: &mut Context<Self>) {
        notify(&self.text("menu.videos"), &self.text("video.failed"), cx);
        self.show_problem("video.failed", cx);
    }
}

fn screen_of(window: isize) -> Option<[i32; 4]> {
    let [left, top, width, height] = place_of(window)?;
    screen::monitor(ScreenPoint { x: left + width / 2, y: top + height / 2 }).ok()
}

fn is_large([_, _, width, height]: &[i32; 4]) -> bool {
    *width >= SMALLEST && *height >= SMALLEST
}

pub fn whole([left, top, width, height]: [i32; 4]) -> Area {
    Area { left, top, width: width.unsigned_abs(), height: height.unsigned_abs() }
}

fn look(cx: &mut Context<MainWindow>) -> Task<()> {
    cx.spawn(async move |this, cx| {
        loop {
            cx.background_executor().timer(LOOK).await;
            let is_open = this.update(cx, |this, cx| {
                let state = this.filming.recorder.as_ref().map(Recorder::state);
                if state.is_some_and(|state| state != State::Running) {
                    this.finish_video(cx);
                }
                cx.notify();
            });
            if is_open.is_err() {
                return;
            }
        }
    })
}
