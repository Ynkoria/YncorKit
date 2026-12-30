use crate::safety::backup::Kind;
use crate::sounds::{Cue, play, play_result};
use crate::wheel;
use gpui::*;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;
use super::{Dialog, MainWindow, Notice, Topic};
use yncorkit_mods::{
    Effect, Folder, Host, Moved, Placed, Report, Saved, Start, load_all, program_file, run,
    set_active, undo, watch,
};
use yncorkit_notebook::add_note;
use yncorkit_platform::journal;
use yncorkit_platform::load::battery;
use yncorkit_platform::shortcut::{Shortcut, Trigger};
use yncorkit_platform::sound::{Change, Source, change_level};
use yncorkit_platform::time::now;
use yncorkit_platform::{question, shell};
use yncorkit_risk::Level;

const SECOND: Duration = Duration::from_secs(1);
const LONGEST_SLEEP: u64 = 600;
const BATTERY_PAUSE: Duration = Duration::from_secs(60);
const DAY: u64 = 24 * 60 * 60;

#[derive(Clone, Default)]
struct Stop(Arc<AtomicBool>);

impl Stop {
    fn set(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    fn is_set(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

struct Watcher {
    stop: Stop,
    _task: Task<()>,
}

impl Drop for Watcher {
    fn drop(&mut self) {
        self.stop.set();
    }
}

struct Running {
    path: PathBuf,
    stop: Stop,
}

pub struct LastRun {
    pub name: String,
    pub moved: Vec<Moved>,
}

#[derive(Default)]
pub struct Automation {
    pub active: Vec<Saved>,
    pub last: Option<LastRun>,
    placed: Placed,
    triggers: Vec<Watcher>,
    running: Vec<Running>,
    waiting: Vec<(Saved, Vec<PathBuf>)>,
}

enum Event {
    Notify(String),
    Copy(String),
    Done(Report),
}

struct AppHost {
    name: String,
    stop: Stop,
    placed: Placed,
    events: async_channel::Sender<Event>,
}

impl Host for AppHost {
    fn folder(&self, folder: Folder) -> Option<PathBuf> {
        folder.path()
    }

    fn battery(&self) -> Option<u32> {
        battery().map(|battery| u32::from(battery.percent))
    }

    fn may_continue(&self) -> bool {
        !self.stop.is_set()
    }

    fn show(&mut self, effect: &Effect) -> bool {
        let open = |target: &Path| shell::open(&target.to_string_lossy(), None).is_ok();
        match effect {
            Effect::Notify(text) => self.events.try_send(Event::Notify(text.clone())).is_ok(),
            Effect::CopyText(text) => self.events.try_send(Event::Copy(text.clone())).is_ok(),
            Effect::Note(text) => add_note(text).is_ok(),
            Effect::OpenFolder(folder) => folder.path().is_some_and(|path| open(&path)),
            Effect::OpenPage(address) => open(Path::new(address)),
            Effect::OpenProgram(name) => program_file(name).is_some_and(|file| open(&file)),
            Effect::Volume(percent) => {
                change_level(&Source::Output, Change::Volume(*percent)).is_ok()
            }
            Effect::Mute => change_level(&Source::Output, Change::Muted(true)).is_ok(),
            Effect::Ask(text) => question::ask(&self.name, text),
            Effect::Wait(minutes) => (0..minutes * 60).all(|_| {
                thread::sleep(SECOND);
                self.may_continue()
            }),
            _ => false,
        }
    }

    fn placed(&mut self, file: &Path) {
        self.placed.add(file);
    }
}

fn seconds_until(hour: u32, minute: u32, now: [u16; 3]) -> u64 {
    let [now_hour, now_minute, now_second] = now.map(u64::from);
    let now = (now_hour * 60 + now_minute) * 60 + now_second;
    let wanted = (u64::from(hour) * 60 + u64::from(minute)) * 60;
    if wanted > now { wanted - now } else { DAY + wanted - now }
}

fn mod_key(number: u32) -> Shortcut {
    let key = Trigger::Key(b'0' + number.min(9) as u8);
    Shortcut { control: true, alt: true, shift: false, trigger: key }
}

impl Automation {
    pub fn is_running(&self, path: &Path) -> bool {
        self.running.iter().any(|running| running.path == path)
    }

    fn stop(&mut self, path: &Path) {
        self.running.iter().filter(|running| running.path == path).for_each(|run| run.stop.set());
        self.waiting.retain(|(saved, _)| saved.path != path);
    }
}

impl MainWindow {
    pub fn restart_mods(&mut self, cx: &mut Context<Self>) {
        self.developer.saved = load_all();
        let is_allowed = self.settings.developer;
        let active = self.developer.saved.iter().filter(|saved| saved.active && is_allowed);
        let active: Vec<_> = active.cloned().collect();
        self.automation.triggers =
            active.iter().filter_map(|saved| self.trigger(saved, cx)).collect();
        let keys = active.iter().filter_map(|saved| match saved.content.start {
            Start::Shortcut { number } => Some(mod_key(number)),
            _ => None,
        });
        wheel::watch_mod_keys(keys.collect(), cx);
        self.automation.active = active;
        cx.notify();
    }

    pub fn toggle_developer(&mut self, cx: &mut Context<Self>) {
        if !self.settings.developer {
            self.back_up(Kind::Risk, cx);
        }
        self.settings.developer = !self.settings.developer;
        self.save_settings(cx);
        if !self.settings.developer {
            let paths: Vec<_> =
                self.automation.active.iter().map(|saved| saved.path.clone()).collect();
            paths.iter().for_each(|path| self.automation.stop(path));
        }
        self.restart_mods(cx);
    }

    fn trigger(&self, saved: &Saved, cx: &mut Context<Self>) -> Option<Watcher> {
        let stop = Stop::default();
        let made = saved.clone();
        let task = match saved.content.start {
            Start::Wheel | Start::Shortcut { .. } => return None,
            Start::Time { hour, minute } => cx.spawn(async move |this, cx| {
                loop {
                    let time = now();
                    let left = seconds_until(hour, minute, [time.hour, time.minute, time.second]);
                    let pause = Duration::from_secs(left.min(LONGEST_SLEEP));
                    cx.background_executor().timer(pause).await;
                    if left > LONGEST_SLEEP {
                        continue;
                    }
                    let start = this.update(cx, |this, cx| this.start_mod(&made, Vec::new(), cx));
                    if start.is_err() {
                        return;
                    }
                }
            }),
            Start::LowBattery { percent } => cx.spawn(async move |this, cx| {
                let is_low = || battery().is_some_and(|now| {
                    !now.plugged_in && u32::from(now.percent) <= percent
                });
                let mut was_low = is_low();
                loop {
                    cx.background_executor().timer(BATTERY_PAUSE).await;
                    let low = is_low();
                    if low && !was_low {
                        let start =
                            this.update(cx, |this, cx| this.start_mod(&made, Vec::new(), cx));
                        if start.is_err() {
                            return;
                        }
                    }
                    was_low = low;
                }
            }),
            Start::NewFile { folder } => {
                let folder = folder.path()?;
                let (sender, receiver) = async_channel::unbounded();
                let (placed, stopped) = (self.automation.placed.clone(), stop.clone());
                let watcher = thread::Builder::new().name("mod".to_owned()).spawn(move || {
                    let send = |files| {
                        let _ = sender.try_send(files);
                    };
                    watch(&folder, &placed, || !stopped.is_set(), send);
                });
                watcher.ok()?;
                cx.spawn(async move |this, cx| {
                    while let Ok(files) = receiver.recv().await {
                        if this.update(cx, |this, cx| this.start_mod(&made, files, cx)).is_err() {
                            return;
                        }
                    }
                })
            }
        };
        Some(Watcher { stop, _task: task })
    }

    pub fn is_mod_key(&self, shortcut: Shortcut) -> bool {
        self.automation.active.iter().any(|saved| match saved.content.start {
            Start::Shortcut { number } => mod_key(number) == shortcut,
            _ => false,
        })
    }

    pub fn mod_key_pressed(&mut self, shortcut: Shortcut, cx: &mut Context<Self>) {
        let is_wanted = |saved: &&Saved| match saved.content.start {
            Start::Shortcut { number } => mod_key(number) == shortcut,
            _ => false,
        };
        let wanted: Vec<_> = self.automation.active.iter().filter(is_wanted).cloned().collect();
        for saved in wanted {
            self.start_mod(&saved, Vec::new(), cx);
        }
    }

    pub fn start_mod(&mut self, saved: &Saved, files: Vec<PathBuf>, cx: &mut Context<Self>) {
        if files.is_empty() && self.automation.is_running(&saved.path) {
            return;
        }
        match saved.content.risk().level {
            Level::Low | Level::Medium => self.run_mod(saved, files, cx),
            Level::High => self.ask_to_run(saved.clone(), files, cx),
            Level::Forbidden => {}
        }
    }

    fn ask_to_run(&mut self, saved: Saved, files: Vec<PathBuf>, cx: &mut Context<Self>) {
        if let Some(Dialog::ModRun { saved: asked, files: known }) = &mut self.dialog
            && *asked == saved
        {
            known.extend(files);
            return cx.notify();
        }
        match self.automation.waiting.iter_mut().find(|(waiting, _)| *waiting == saved) {
            Some((_, known)) => known.extend(files),
            None => self.automation.waiting.push((saved, files)),
        }
        if self.dialog.is_none() {
            wheel::show_main(Some(Box::new(|this, _, cx| this.show_waiting_mod(cx))), cx);
        }
    }

    pub fn show_waiting_mod(&mut self, cx: &mut Context<Self>) {
        if self.dialog.is_none() && !self.automation.waiting.is_empty() {
            let (saved, files) = self.automation.waiting.remove(0);
            self.dialog = Some(Dialog::ModRun { saved, files });
            self.consent = false;
        }
        cx.notify();
    }

    pub fn run_mod(&mut self, saved: &Saved, files: Vec<PathBuf>, cx: &mut Context<Self>) {
        let (events, receiver) = async_channel::unbounded();
        let stop = Stop::default();
        let mut host = AppHost {
            name: saved.content.name.clone(),
            stop: stop.clone(),
            placed: self.automation.placed.clone(),
            events,
        };
        let made = saved.content.clone();
        let worker = thread::Builder::new().name("mod".to_owned()).spawn(move || {
            let report = run(&made, &files, &mut host);
            let _ = host.events.try_send(Event::Done(report));
        });
        if let Err(error) = worker {
            journal::note(format_args!("Could not start the mod: {error}"));
            return self.show_problem("mods.message.not_started", cx);
        }
        self.automation.running.push(Running { path: saved.path.clone(), stop: stop.clone() });
        let name = saved.content.name.clone();
        cx.spawn(async move |this, cx| {
            while let Ok(event) = receiver.recv().await {
                let name = name.clone();
                let stop = stop.clone();
                let result = this.update(cx, |this, cx| match event {
                    Event::Notify(text) => this.notify_from_mod(&name, text, cx),
                    Event::Copy(text) => {
                        cx.write_to_clipboard(ClipboardItem::new_string(text));
                    }
                    Event::Done(report) => {
                        this.automation.running.retain(|run| !Arc::ptr_eq(&run.stop.0, &stop.0));
                        this.mod_finished(name, report, cx);
                    }
                });
                if result.is_err() {
                    return;
                }
            }
        })
        .detach();
        cx.notify();
    }

    fn notify_from_mod(&mut self, name: &str, text: String, cx: &mut Context<Self>) {
        wheel::notify(name, &text, cx);
        self.notifications.add(Topic::Mod, name.to_owned().into(), Some(text.clone().into()));
        let text = SharedString::from(format!("{name}: {text}"));
        self.notice = Some(Notice { text, is_problem: false });
        play(Cue::Done);
        cx.notify();
    }

    fn mod_finished(&mut self, name: String, report: Report, cx: &mut Context<Self>) {
        if report.changed + report.skipped + report.failed > 0 {
            let text = self
                .text("mods.finished")
                .replace("{changed}", &report.changed.to_string())
                .replace("{skipped}", &report.skipped.to_string())
                .replace("{failed}", &report.failed.to_string())
                .replace("{name}", &name);
            let text = SharedString::from(text);
            self.notifications.add(Topic::Mod, name.clone().into(), Some(text.clone()));
            self.notice = Some(Notice { text, is_problem: report.failed > 0 });
            play_result(report.failed > 0);
        }
        if !report.moved.is_empty() {
            self.automation.last = Some(LastRun { name, moved: report.moved });
        }
        cx.notify();
    }

    pub fn undo_last_mod(&mut self, cx: &mut Context<Self>) {
        let Some(last) = self.automation.last.take() else {
            return;
        };
        for step in &last.moved {
            self.automation.placed.add(&step.from);
        }
        let (count, left) = undo(&last.moved);
        let name = if left.is_empty() { "mods.undone" } else { "mods.partly_undone" };
        let text = self.counted_text(name, count);
        self.notice = Some(Notice { text, is_problem: !left.is_empty() });
        if !left.is_empty() {
            self.automation.last = Some(LastRun { moved: left, ..last });
        }
        cx.notify();
    }

    pub fn toggle_mod(&mut self, saved: &Saved, window: &mut Window, cx: &mut Context<Self>) {
        if saved.active {
            self.automation.stop(&saved.path);
            return self.set_mod_active(saved, false, cx);
        }
        if saved.content.steps.is_empty() || saved.content.unfinished() > 0 {
            self.developer.message = Some("not_finished");
            return cx.notify();
        }
        if saved.content.risk().level == Level::Low {
            self.set_mod_active(saved, true, cx);
        } else {
            self.open_dialog(Dialog::ModStart(saved.clone()), window, cx);
        }
    }

    pub fn set_mod_active(&mut self, saved: &Saved, active: bool, cx: &mut Context<Self>) {
        self.developer.message = set_active(saved, active).err().map(|error| {
            journal::note(format_args!("Could not change the mod: {error}"));
            "not_saved"
        });
        self.restart_mods(cx);
    }

    pub fn forget_mod(&mut self, path: &Path, cx: &mut Context<Self>) {
        self.automation.stop(path);
        self.restart_mods(cx);
    }
}

#[cfg(test)]
mod tests {
    use super::{DAY, Shortcut, mod_key, seconds_until};

    #[test]
    fn a_time_comes_once_a_day() {
        assert_eq!(seconds_until(9, 0, [8, 59, 30]), 30);
        assert_eq!(seconds_until(9, 0, [9, 0, 0]), DAY);
        assert_eq!(seconds_until(0, 5, [23, 55, 0]), 600);
    }

    #[test]
    fn mod_keys_are_real_shortcuts() {
        for number in 1..=9 {
            let key = mod_key(number);
            assert_eq!(Shortcut::parse(&key.text()), Some(key));
            assert_eq!(key.text(), format!("Ctrl + Alt + {number}"));
        }
    }
}
