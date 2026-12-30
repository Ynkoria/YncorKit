use super::facts::{Reader, pause};
use super::launch::{grouped, merged};
use super::state::Bar;
use crate::taskbar::settings::{Fill, Link, Part, Tint};
use crate::taskbar::zones::{drifting, is_near, nearer, toward};
use gpui::{AppContext, Context};
use std::time::{Duration, Instant};
use yncorkit_platform::bar::{
    Region, WindowsPin, glow, regions, running, tones, tones_of, windows_pins, windows_pins_changed,
};

const TONE_CELLS: usize = 48;
const TONE_LOOK: Duration = Duration::from_millis(300);
const LIVE_LOOK: Duration = Duration::from_millis(140);
const LIVE_TIME: Duration = Duration::from_secs(2);
const TONE_STEP: Duration = Duration::from_millis(50);
const GLOW_LOOK: Duration = Duration::from_millis(600);
const GLOW_STEP: Duration = Duration::from_millis(70);
const AWAY_LOOK: Duration = Duration::from_millis(900);
const SAME: u32 = 3;
const APP_LOOK: Duration = Duration::from_millis(1200);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Look {
    Away,
    Glow,
    Regions,
    Tones,
}

enum Seen {
    Glow(Vec<u32>),
    Regions(Vec<Region>),
    Tones(Vec<u32>),
}

impl Bar {
    pub(super) fn read_facts(&mut self, cx: &mut Context<Self>) {
        let style = self.style().clone();
        self._facts = Some(cx.spawn(async move |this, cx| {
            let (mut reader, wait) = (Reader::default(), pause(&style));
            loop {
                let used = style.clone();
                let job = cx.background_spawn(async move {
                    let facts = reader.read(&used);
                    (reader, facts)
                });
                let facts;
                (reader, facts) = job.await;
                let shown = this.update(cx, |this, cx| {
                    if this.facts != facts {
                        this.facts = facts;
                        cx.notify();
                    }
                });
                if shown.is_err() {
                    return;
                }
                cx.background_executor().timer(wait).await;
            }
        }));
    }

    pub(super) fn read_programs(&mut self, cx: &mut Context<Self>) {
        let parts = &self.style().parts;
        let has_windows = parts.has(Part::Windows);
        if !has_windows && !parts.has(Part::Pins) && !parts.has(Part::Apps) {
            self._programs = None;
            self.programs.clear();
            return;
        }
        self._programs = Some(cx.spawn(async move |this, cx| {
            loop {
                let Ok(known) = this.update(cx, |this, _| this.pins_changed) else {
                    return;
                };
                let job = cx.background_spawn(async move {
                    let changed = has_windows.then(windows_pins_changed);
                    let pins = (has_windows && changed != known).then(windows_pins);
                    (grouped(running()), changed, pins)
                });
                let (found, changed, pins) = job.await;
                let shown = this.update(cx, |this, cx| {
                    this.pins_changed = changed;
                    if let Some(pins) = pins {
                        this.windows_pins = pins.into_iter().map(link_to).collect();
                        this.centers.clear();
                        cx.notify();
                    }
                    let found = merged(&this.programs, found);
                    if this.programs != found {
                        this.programs = found;
                        this.centers.clear();
                        cx.notify();
                    }
                });
                if shown.is_err() {
                    return;
                }
                cx.background_executor().timer(APP_LOOK).await;
            }
        }));
    }

    fn looking(&self) -> Look {
        let (Some(state), style) = (&self.state, self.style()) else {
            return Look::Away;
        };
        let color = &style.color;
        match self.fill(state.front) {
            Fill::Ambience => Look::Glow,
            Fill::Clear => Look::Regions,
            Fill::Theme | Fill::Windows if style.music.tint != Tint::Above => Look::Away,
            Fill::Solid | Fill::Gradient if color.opacity >= 99 && style.music.tint != Tint::Above => Look::Away,
            _ => Look::Tones,
        }
    }

    pub(super) fn read_tones(&mut self, cx: &mut Context<Self>) {
        let edge = self.style().shape.edge;
        self._tones = Some(cx.spawn(async move |this, cx| {
            let mut changed = Instant::now();
            loop {
                let wanted = this.update(cx, |this, _| {
                    let look = this.looking();
                    this.state.as_ref().map(|state| (look, state.shelf, state.screen))
                });
                let Ok(wanted) = wanted else {
                    return;
                };
                let Some((look, shelf, screen)) = wanted.filter(|(look, ..)| *look != Look::Away) else {
                    cx.background_executor().timer(AWAY_LOOK).await;
                    continue;
                };
                let job = cx.background_spawn(async move {
                    match look {
                        Look::Glow => glow(screen, shelf, edge).map(Seen::Glow),
                        Look::Regions => regions(shelf, edge).map(Seen::Regions),
                        _ => tones(shelf, edge, TONE_CELLS as u32).map(Seen::Tones),
                    }
                });
                let found = job.await;
                let looked = Instant::now();
                let (pause, step) = match look {
                    Look::Glow => (GLOW_LOOK, GLOW_STEP),
                    Look::Regions if changed.elapsed() < LIVE_TIME => (LIVE_LOOK, TONE_STEP),
                    _ => (TONE_LOOK, TONE_STEP),
                };
                while let Ok(found) = &found {
                    match this.update(cx, |this, cx| this.go_toward(found, cx)) {
                        Err(_) => return,
                        Ok(false) => break,
                        Ok(true) => changed = Instant::now(),
                    }
                    if looked.elapsed() >= pause {
                        break;
                    }
                    cx.background_executor().timer(step).await;
                }
                cx.background_executor().timer(pause.saturating_sub(looked.elapsed())).await;
            }
        }));
    }

    fn go_toward(&mut self, seen: &Seen, cx: &mut Context<Self>) -> bool {
        match seen {
            Seen::Regions(wanted) if self.regions != *wanted => {
                self.regions = toward(&self.regions, wanted);
                self.tones = tones_of(&self.regions, TONE_CELLS);
            }
            Seen::Tones(wanted) if self.tones != *wanted => {
                let is_known = self.tones.len() == wanted.len();
                let pairs = self.tones.iter().zip(wanted);
                self.tones = if is_known {
                    pairs.map(|(shown, wanted)| nearer(*shown, *wanted)).collect()
                } else {
                    wanted.clone()
                };
            }
            Seen::Glow(wanted) if !is_near(&self.tones, wanted, SAME) => {
                self.tones = drifting(&self.tones, wanted);
            }
            _ => return false,
        }
        cx.notify();
        true
    }
}

fn link_to(pin: WindowsPin) -> Link {
    Link {
        name: pin.name,
        target: pin.link.to_string_lossy().into_owned(),
        program: pin.program.map(|program| program.to_string_lossy().into_owned()),
    }
}
