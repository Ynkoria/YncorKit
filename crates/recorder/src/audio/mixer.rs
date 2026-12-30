use crate::recorder::Order;
use yncorkit_video::clock::{Clock, SECOND, now};
use yncorkit_video::types::SOUND_PACE;
use yncorkit_video::SoundKind;
use yncorkit_video::writer::Pair;
use super::source::{Origin, Source};
use super::blend::add_sound;
use super::track::Track;
use super::watch::{News, Watch};

const LATENESS: i64 = SOUND_PACE as i64 / 5;
const RETRY: i64 = SECOND;
const FALLING: u32 = 90;
const WHOLE: i32 = 100;

pub type Sound = (SoundKind, Vec<Pair>);

pub struct Taken {
    pub place: u64,
    pub count: usize,
    pub parts: Vec<Sound>,
}

pub struct Mixer {
    lines: Vec<Line>,
    watch: Option<Watch>,
    heard: Vec<SoundKind>,
    written: i64,
}

struct Line {
    kind: SoundKind,
    origin: Origin,
    volume: u32,
    peak: u32,
    source: Option<Source>,
    was_open: bool,
    track: Track,
    retry_at: i64,
}

impl Mixer {
    pub fn open(kinds: &[SoundKind], order: &Order) -> Self {
        let has_apps = order.apps.is_some() && kinds.contains(&SoundKind::Computer);
        let watch = order.apps.as_ref().filter(|_| has_apps);
        let watch = watch.and_then(|apps| Watch::start(apps.clone(), order.computer_volume).ok());
        let whole = kinds.iter().filter(|kind| watch.is_none() || **kind != SoundKind::Computer);
        let lines = whole.map(|kind| {
            let (wanted, volume) = match kind {
                SoundKind::Computer | SoundKind::App(_) => {
                    (order.app.map_or(Origin::Computer, Origin::App), order.computer_volume)
                }
                SoundKind::Microphone => {
                    let device = order.microphone_device.clone();
                    (Origin::Microphone(device), order.microphone_volume)
                }
            };
            let (origin, source) = match Source::open(&wanted) {
                Err(_) if matches!(wanted, Origin::App(_)) => {
                    (Origin::Computer, Source::open(&Origin::Computer).ok())
                }
                opened => (wanted, opened.ok()),
            };
            let was_open = source.is_some();
            let track = Track::default();
            Line { kind: *kind, origin, volume, peak: 0, source, was_open, track, retry_at: 0 }
        });
        Self { lines: lines.collect(), watch, heard: Vec::new(), written: 0 }
    }

    pub fn peaks(&self) -> impl Iterator<Item = (SoundKind, u32)> {
        self.lines.iter().map(|line| (line.kind, line.peak))
    }

    pub fn has_only_app(&self) -> bool {
        self.watch.is_some() || self.lines.iter().any(|line| matches!(line.origin, Origin::App(_)))
    }

    pub fn has(&self, kind: SoundKind) -> bool {
        self.lines.iter().any(|line| line.kind == kind)
    }

    pub fn was_open(&self, kind: SoundKind) -> bool {
        self.heard.contains(&kind)
            || self.lines.iter().any(|line| !kind.is_app() && line.kind == kind && line.was_open)
    }

    fn follow_apps(&mut self) {
        for news in self.watch.iter().flat_map(Watch::news) {
            match news {
                News::Opened { name, process, volume, source } => self.lines.push(Line {
                    kind: SoundKind::app(&name),
                    origin: Origin::App(process),
                    volume,
                    peak: 0,
                    source: Some(source),
                    was_open: true,
                    track: Track::default(),
                    retry_at: 0,
                }),
                News::Closed(process) => {
                    self.lines.retain(|line| {
                        !line.kind.is_app() || !matches!(line.origin, Origin::App(id) if id == process)
                    });
                }
            }
        }
    }

    pub fn read(&mut self, clock: &Clock) {
        self.follow_apps();
        let place = |time: i64| {
            let place = clock.place(time) * i64::from(SOUND_PACE) / SECOND;
            (!clock.is_paused()).then_some(place)
        };
        for line in &mut self.lines {
            match &line.source {
                Some(source) => {
                    if source.read(&mut line.track, place).is_err() {
                        line.source = None;
                        line.retry_at = now() + RETRY;
                    }
                }
                None if now() >= line.retry_at => {
                    line.source = Source::open(&line.origin).ok();
                    line.was_open |= line.source.is_some();
                    line.retry_at = now() + RETRY;
                }
                None => {}
            }
        }
    }

    pub fn take(&mut self, position: i64, is_last: bool) -> Option<Taken> {
        let end = position * i64::from(SOUND_PACE) / SECOND;
        let end = if is_last { end } else { end - LATENESS };
        let count = usize::try_from(end - self.written).ok().filter(|count| *count > 0)?;
        let place = self.written;
        let mut parts: Vec<Sound> = Vec::new();
        for line in &mut self.lines {
            let mut sound = vec![[0; 2]; count];
            line.track.move_into(place, &mut sound);
            change_volume(&mut sound, line.volume);
            let peak = loudest(&sound);
            line.peak = peak.max(line.peak * FALLING / 100);
            if line.kind.is_app() && !self.heard.contains(&line.kind) {
                if peak == 0 {
                    continue;
                }
                self.heard.push(line.kind);
            }
            match parts.iter_mut().find(|(kind, _)| *kind == line.kind) {
                Some((_, sum)) => add_sound(sum, &sound),
                None => parts.push((line.kind, sound)),
            }
        }
        let taken = Taken { place: place as u64, count, parts };
        self.written = end;
        Some(taken)
    }
}

fn change_volume(sound: &mut [Pair], volume: u32) {
    let volume = volume.min(WHOLE as u32) as i32;
    if volume < WHOLE {
        for side in sound.iter_mut().flatten() {
            *side = (i32::from(*side) * volume / WHOLE) as i16;
        }
    }
}

fn loudest(sound: &[Pair]) -> u32 {
    sound.iter().flatten().map(|side| u32::from(side.unsigned_abs())).max().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::{change_volume, loudest};

    #[test]
    fn a_volume_lowers_every_side() {
        let mut sound = [[1_000, -30_000], [0, 20]];
        change_volume(&mut sound, 50);
        assert_eq!(sound, [[500, -15_000], [0, 10]]);
        assert_eq!(loudest(&sound), 15_000);
    }

    #[test]
    fn a_whole_volume_changes_nothing() {
        let mut sound = [[i16::MIN, i16::MAX]];
        change_volume(&mut sound, 100);
        assert_eq!(sound, [[i16::MIN, i16::MAX]]);
    }
}
