use super::apps::{Programs, read_apps};
use super::source::{Origin, Source};
use crate::recorder::AppLevel;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread::{Builder, JoinHandle};
use std::time::Duration;
use yncorkit_video::Result;
use yncorkit_video::media::MediaSession;

const PACE: Duration = Duration::from_millis(500);
const PATIENCE: Duration = Duration::from_secs(3);
const WHOLE: u32 = 100;

pub enum News {
    Opened { name: String, process: u32, volume: u32, source: Source },
    Closed(u32),
}

pub struct Watch {
    news: Receiver<News>,
    stop: Option<Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

struct Watcher {
    levels: Vec<AppLevel>,
    volume: u32,
    known: Vec<u32>,
    news: Sender<News>,
}

impl Watch {
    pub fn start(levels: Vec<AppLevel>, volume: u32) -> Result<Self> {
        Source::open(&Origin::App(std::process::id()))?;
        let (sender, news) = channel();
        let (stop, stopped) = channel::<()>();
        let (ready, is_ready) = channel();
        let mut watcher = Watcher { levels, volume, known: Vec::new(), news: sender };
        let thread = Builder::new().name("app-sounds".to_owned()).spawn(move || {
            let Ok(_session) = MediaSession::open() else {
                return;
            };
            let _ = watcher.look();
            let _ = ready.send(());
            while stopped.recv_timeout(PACE) == Err(RecvTimeoutError::Timeout) {
                let _ = watcher.look();
            }
        })?;
        let _ = is_ready.recv_timeout(PATIENCE);
        Ok(Self { news, stop: Some(stop), thread: Some(thread) })
    }

    pub fn news(&self) -> impl Iterator<Item = News> {
        self.news.try_iter()
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.stop = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Watcher {
    fn look(&mut self) -> Result<()> {
        let programs = Programs::read()?;
        let news = &self.news;
        self.known.retain(|process| {
            let is_running = programs.is_running(*process);
            if !is_running {
                let _ = news.send(News::Closed(*process));
            }
            is_running
        });
        for app in read_apps(&programs)? {
            let volume = volume_of(&self.levels, &app.name) * self.volume / WHOLE;
            if volume == 0 || self.known.contains(&app.process) {
                continue;
            }
            if let Ok(source) = Source::open(&Origin::App(app.process)) {
                self.known.push(app.process);
                let (name, process) = (app.name, app.process);
                let _ = self.news.send(News::Opened { name, process, volume, source });
            }
        }
        Ok(())
    }
}

fn volume_of(levels: &[AppLevel], name: &str) -> u32 {
    let known = levels.iter().find(|level| level.name == name);
    known.map_or(WHOLE, |level| if level.is_on { level.volume.min(WHOLE) } else { 0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_app_is_heard_and_a_muted_one_is_not() {
        let level = |name: &str, is_on| AppLevel { name: name.to_owned(), is_on, volume: 40 };
        let levels = [level("Discord", true), level("Spotify", false)];
        let volumes = ["Discord", "Spotify", "Osu!"].map(|name| volume_of(&levels, name));
        assert_eq!(volumes, [40, 0, 100]);
    }
}
