use gpui::*;
use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use std::time::Duration;
use super::MainWindow;
use super::filming::whole;
use super::recovery::mend_sounds;
use crate::feature::Feature;
use crate::sounds::{Cue, Quiet, play, play_result};
use crate::wheel::{VideoOptions, notify};
use yncorkit_notebook::{forget_video, keep_video, new_recording, new_replay_folder};
use yncorkit_platform::{journal, screen};
use yncorkit_recorder::{Order, Replay, State};
use yncorkit_video::Area;

const LOOK: Duration = Duration::from_secs(2);

#[derive(Default)]
pub struct Replaying {
    replay: Option<Replay>,
    used: Option<(Order, u32)>,
    is_wanted: bool,
    is_opening: bool,
    is_saving: bool,
    quiet: Option<Quiet>,
    _looking: Option<Task<()>>,
}

impl Replaying {
    pub fn is_wanted(&self) -> bool {
        self.is_wanted
    }

    pub fn is_running(&self) -> bool {
        self.replay.is_some()
    }

    pub fn is_saving(&self) -> bool {
        self.is_saving
    }

    pub fn rest(&mut self) -> Option<Replay> {
        self._looking = None;
        self.replay.take()
    }
}

impl MainWindow {
    pub fn toggle_replay(&mut self, cx: &mut Context<Self>) {
        if self.replay.is_wanted {
            self.stop_replay(cx);
        } else if !self.refuses_in_safe_mode(cx) {
            self.replay.is_wanted = true;
            self.wake_replay(cx);
        }
        cx.notify();
    }

    pub fn stop_replay(&mut self, cx: &mut Context<Self>) {
        self.replay.is_wanted = false;
        let (replay, quiet) = (self.replay.rest(), self.replay.quiet.take());
        cx.background_spawn(async move { drop((replay, quiet)) }).detach();
        self.update_video_keys(cx);
    }

    pub fn wake_replay(&mut self, cx: &mut Context<Self>) {
        let replay = &self.replay;
        let is_needed = replay.is_wanted && !replay.is_opening && !replay.is_running();
        if !is_needed || self.filming.is_working() || !self.has(Feature::Recorder) {
            return;
        }
        let Ok(screen) = screen::monitor(screen::pointer()) else {
            return self.replay_ended("replay.failed", cx);
        };
        let used = wanted_order(&self.settings.tools.video);
        let (order, seconds) = (Order { area: whole(screen), ..used.0.clone() }, used.1);
        let takes_everything = order.sound && order.apps.is_none();
        self.replay.quiet = takes_everything.then(Quiet::keep);
        self.replay.is_opening = true;
        self.replay.used = Some(used);
        let job = cx.background_spawn(async move {
            let folder = new_replay_folder().map_err(|error| error.to_string())?;
            Replay::start(order, seconds, folder).map_err(|error| error.to_string())
        });
        cx.spawn(async move |this, cx| {
            let started = job.await;
            let _ = this.update(cx, |this, cx| this.replay_started(started, cx));
        })
        .detach();
    }

    fn replay_started(&mut self, started: Result<Replay, String>, cx: &mut Context<Self>) {
        self.replay.is_opening = false;
        match started {
            Ok(replay) if self.replay.is_wanted && !self.filming.is_working() => {
                self.replay.replay = Some(replay);
                self.replay._looking = Some(look(cx));
                self.update_video_keys(cx);
            }
            Ok(replay) => {
                cx.background_spawn(async move { drop(replay) }).detach();
            }
            Err(problem) => {
                journal::note(format_args!("Could not keep the last moments: {problem}"));
                self.replay_ended("replay.failed", cx);
            }
        }
        cx.notify();
    }

    fn replay_ended(&mut self, text: &'static str, cx: &mut Context<Self>) {
        self.stop_replay(cx);
        self.videos.message = Some(text);
        play(Cue::Problem);
        notify(&self.text("replay.title"), &self.text(text), cx);
        cx.notify();
    }

    pub fn save_replay(&mut self, cx: &mut Context<Self>) {
        let Some(replay) = self.replay.replay.as_ref().filter(|_| !self.replay.is_saving) else {
            return;
        };
        let Ok(path) = new_recording() else {
            return self.replay_saved(Err("no folder".to_owned()), cx);
        };
        let (sender, receiver) = channel();
        replay.save(path.clone(), move |saved| {
            let _ = sender.send(saved);
        });
        self.replay.is_saving = true;
        let job = cx.background_spawn(async move {
            let saved = receiver.recv().map_err(|error| error.to_string());
            let saved = saved.and_then(|saved| saved.map_err(|error| error.to_string()));
            keep(&path, saved)
        });
        cx.spawn(async move |this, cx| {
            let saved = job.await;
            let _ = this.update(cx, |this, cx| this.replay_saved(saved, cx));
        })
        .detach();
        cx.notify();
    }

    fn replay_saved(&mut self, saved: Result<PathBuf, String>, cx: &mut Context<Self>) {
        self.replay.is_saving = false;
        let text = match saved {
            Ok(_) => "replay.saved",
            Err(problem) => {
                journal::note(format_args!("Could not save the last moments: {problem}"));
                "replay.not_saved"
            }
        };
        self.videos.message = Some(text);
        play_result(text != "replay.saved");
        notify(&self.text("replay.title"), &self.text(text), cx);
        self.refresh_notes(cx);
        cx.notify();
    }

    fn check_replay(&mut self, cx: &mut Context<Self>) {
        match self.replay.replay.as_ref().map(Replay::state) {
            Some(State::Running) if self.replay.is_saving => {}
            Some(State::Running) => {
                if self.replay.used.as_ref() != Some(&wanted_order(&self.settings.tools.video)) {
                    self.restart_replay(cx);
                }
            }
            Some(State::DiskFull) => self.replay_ended("replay.disk_full", cx),
            Some(state) => {
                journal::note(format_args!("The last moments are not kept anymore: {state:?}"));
                self.replay_ended("replay.ended", cx);
            }
            None => {}
        }
    }

    fn restart_replay(&mut self, cx: &mut Context<Self>) {
        let replay = self.replay.replay.take();
        let job = cx.background_spawn(async move { drop(replay) });
        self.replay._looking = Some(cx.spawn(async move |this, cx| {
            job.await;
            let _ = this.update(cx, Self::wake_replay);
        }));
    }
}

fn wanted_order(options: &VideoOptions) -> (Order, u32) {
    let nowhere = Area { left: 0, top: 0, width: 0, height: 0 };
    let order = Order { camera: None, ..options.order(PathBuf::new(), nowhere, None) };
    (order, options.replay_seconds())
}

fn keep(path: &Path, saved: Result<(), String>) -> Result<PathBuf, String> {
    let kept = saved.and_then(|()| {
        let _ = mend_sounds(path);
        keep_video(path).map_err(|error| error.to_string())
    });
    if kept.is_err() {
        forget_video(path);
    }
    kept
}

fn look(cx: &mut Context<MainWindow>) -> Task<()> {
    cx.spawn(async move |this, cx| {
        loop {
            cx.background_executor().timer(LOOK).await;
            if this.update(cx, MainWindow::check_replay).is_err() {
                return;
            }
        }
    })
}
