use crate::feature::Feature;
use gpui::*;
use std::sync::Arc;
use std::time::Duration;
use super::editor::drawable;
use super::{MainWindow, Page};
use yncorkit_notebook::{encode, save_screenshot, videos_folder};
use yncorkit_platform::journal;
use yncorkit_platform::microphones::{Microphone, microphones};
use yncorkit_platform::screen::{self, Capture};
use yncorkit_platform::windows_list::{OpenWindow, find_window, open_windows};
use yncorkit_platform::process::program_of;
use yncorkit_platform::startup::description;
use yncorkit_recorder::{PlayingApp, playing_apps};
use yncorkit_video::room::free_room;
use yncorkit_video::{CameraDevice, Codec, Picture, available, cameras};
use crate::wheel::{Target, hide_main, show_main};

const PACE: Duration = Duration::from_secs(1);
const HIDING: Duration = Duration::from_millis(250);
const ROOM: (i32, i32) = (800, 450);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RecorderTab {
    #[default]
    Picture,
    Sound,
    More,
}

enum Origin {
    Screen,
    Window(Option<OpenWindow>, String),
}

#[derive(Default)]
struct Seen {
    wanted: Option<isize>,
    window: Option<OpenWindow>,
    picture: Option<Arc<RenderImage>>,
}

#[derive(Default)]
pub struct Preview {
    pub tab: RecorderTab,
    pub free: Option<u64>,
    pub picture: Option<Arc<RenderImage>>,
    pub codecs: Vec<Codec>,
    pub microphones: Vec<Microphone>,
    pub cameras: Vec<CameraDevice>,
    pub is_list_open: bool,
    pub apps: Option<Vec<PlayingApp>>,
    pub windows: Vec<OpenWindow>,
    pub are_windows_open: bool,
    _watching: Option<Task<()>>,
}

impl MainWindow {
    pub fn update_preview(&mut self, cx: &mut Context<Self>) {
        if self.streaming()
            && let Some(picture) = self.preview.picture.take()
        {
            cx.drop_image(picture, None);
        }
        if self.page != Page::Recorder || !self.has(Feature::Recorder) {
            if let Some(picture) = std::mem::take(&mut self.preview).picture {
                cx.drop_image(picture, None);
            }
        } else if self.preview._watching.is_none() {
            self.preview._watching = Some(watch(cx));
        }
    }

    pub fn read_microphones(&mut self, cx: &mut Context<Self>) {
        let job = cx.background_spawn(async { microphones() });
        cx.spawn(async move |this, cx| {
            let found = job.await.unwrap_or_default();
            let _ = this.update(cx, |this, cx| {
                this.preview.microphones = found;
                cx.notify();
            });
        })
        .detach();
    }

    pub fn show_windows(&mut self, cx: &mut Context<Self>) {
        self.preview.are_windows_open = true;
        let job = cx.background_spawn(async { open_windows() });
        cx.spawn(async move |this, cx| {
            let found = job.await;
            let _ = this.update(cx, |this, cx| {
                this.preview.windows = found;
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub fn choose_window(&mut self, window: Option<OpenWindow>, cx: &mut Context<Self>) {
        self.preview.are_windows_open = false;
        let app = window.as_ref().map(|window| window.app.name.clone());
        self.filming.window = window;
        self.change_tools(|tools| tools.video.window_app = app, cx);
    }

    fn preview_origin(&self) -> Origin {
        let options = &self.settings.tools.video;
        match (options.target, &options.window_app) {
            (Target::Window, Some(app)) => Origin::Window(self.filming.window.clone(), app.clone()),
            _ => Origin::Screen,
        }
    }

    fn show_preview(&mut self, seen: Seen, cx: &mut Context<Self>) {
        if self.streaming() {
            return;
        }
        let known = self.filming.window.as_ref().map(|window| window.handle);
        if seen.window.is_some() && known == seen.wanted {
            self.filming.window = seen.window;
        }
        if let Some(old) = std::mem::replace(&mut self.preview.picture, seen.picture) {
            cx.drop_image(old, None);
        }
        cx.notify();
    }

    fn needs_apps(&self) -> bool {
        let options = &self.settings.tools.video;
        self.preview.tab == RecorderTab::Sound && options.sound && options.mixer
    }

    pub fn save_frame(&mut self, cx: &mut Context<Self>) {
        let is_hiding = hide_main(cx);
        let at = screen::pointer();
        let timer = cx.background_executor().clone();
        let job = cx.background_spawn(async move {
            if is_hiding {
                timer.timer(HIDING).await;
            }
            screen::wait_for_redraw();
            let capture = screen::capture(at).map_err(|error| error.to_string())?;
            let saved = encode(&capture).and_then(|png| save_screenshot(&png));
            saved.map_err(|error| error.to_string())
        });
        cx.spawn(async move |this, cx| {
            let saved = job.await;
            let _ = this.update(cx, |this, cx| {
                this.videos.message = Some(match saved {
                    Ok(()) => "video.frame_saved",
                    Err(problem) => {
                        journal::note(format_args!("Could not save the picture: {problem}"));
                        "video.frame_failed"
                    }
                });
                this.refresh_gallery(cx);
                cx.notify();
            });
            if is_hiding {
                cx.update(|cx| show_main(None, cx));
            }
        })
        .detach();
    }
}

fn watch(cx: &mut Context<MainWindow>) -> Task<()> {
    cx.spawn(async move |this, cx| {
        let known = cx.background_spawn(async { (available(), microphones(), cameras()) }).await;
        let _ = this.update(cx, |this, cx| {
            this.preview.codecs = known.0;
            this.preview.microphones = known.1.unwrap_or_default();
            this.preview.cameras = known.2.unwrap_or_default();
            cx.notify();
        });
        loop {
            let seen = this.update(cx, |this, cx| {
                let is_seen = cx.active_window().is_some();
                let is_seen = is_seen && !this.filming.is_active() && !this.streaming();
                (is_seen.then(|| this.preview_origin()), is_seen && this.needs_apps())
            });
            let Ok((origin, needs_apps)) = seen else {
                return;
            };
            let job = async move { (free_space(), needs_apps.then(|| playing_apps(title_of))) };
            let (free, apps) = cx.background_spawn(job).await;
            let _ = this.update(cx, |this, cx| {
                this.preview.free = free;
                if let Some(Ok(apps)) = apps {
                    this.preview.apps = Some(apps);
                }
                cx.notify();
            });
            if let Some(origin) = origin {
                let job = cx.background_spawn(async move { look_at(origin) });
                let seen = job.await;
                let _ = this.update(cx, |this, cx| this.show_preview(seen, cx));
            }
            cx.background_executor().timer(PACE).await;
        }
    })
}

fn title_of(process: u32) -> Option<String> {
    description(&program_of(process)?)
}

fn look_at(origin: Origin) -> Seen {
    let Origin::Window(wanted, app) = origin else {
        let picture = screen::capture_small(screen::pointer(), ROOM).ok();
        return Seen { picture: picture.and_then(shown), ..Seen::default() };
    };
    let window = find_window(wanted.as_ref(), &app);
    let picture = window.as_ref().and_then(|window| screen::capture_window(window.handle, ROOM).ok());
    let wanted = wanted.map(|window| window.handle);
    Seen { wanted, window, picture: picture.and_then(shown) }
}

fn shown(capture: Capture) -> Option<Arc<RenderImage>> {
    let Capture { width, height, pixels } = capture;
    drawable(Picture { width, height, pixels })
}

fn free_space() -> Option<u64> {
    videos_folder().ok().and_then(|folder| free_room(&folder))
}
