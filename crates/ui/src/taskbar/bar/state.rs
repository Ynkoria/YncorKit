use super::facts::Facts;
use super::launch::Program;
use super::menu::Menu;
use super::music::Music;
use super::pictures::Pictures;
use super::pieces::{Pieces, Spot, Spots, native};
use crate::language::Translation;
use crate::style::{motion_time, use_script, use_theme};
use crate::taskbar::link::{Look, Wish, Word, Work};
use crate::taskbar::settings::{BarStyle, Fill, Link, Space};
use crate::taskbar::surface::{Surface, used_fill};
use crate::taskbar::tints::Sleeve;
use crate::taskbar::visuals::Kind;
use crate::taskbar::zones::{Paint, paint_at};
use crate::wheel::{Playing, native_window};
use async_channel::Sender;
use gpui::*;
use std::collections::HashMap;
use std::time::{Duration, Instant, SystemTime};
use yncorkit_platform::bar::{Area, Edge, Front, Keeper, Region, State, Wanted, WinKeys, has_contrast_theme, height_room};
use yncorkit_platform::{bar, overlay};

const HINT_ROOM: f32 = 40.;
const NOTE_TIME: Duration = Duration::from_secs(4);
const SLIDING: Duration = Duration::from_millis(170);
const HIDDEN_LINE: i32 = 3;

#[derive(Clone, Copy, Debug)]
pub struct Slide {
    from: f32,
    to: f32,
    started: Instant,
}

impl Slide {
    pub fn at(place: f32) -> Self {
        Self { from: place, to: place, started: Instant::now() }
    }

    pub fn go(&mut self, to: f32) {
        if self.to != to {
            *self = Self { from: self.now(), to, started: Instant::now() };
        }
    }

    pub fn now(&self) -> f32 {
        let total = motion_time(SLIDING).as_secs_f32();
        let part = if total > 0. { (self.started.elapsed().as_secs_f32() / total).min(1.) } else { 1. };
        self.from + (self.to - self.from) * (1. - (1. - part).powi(3))
    }

    pub fn is_moving(&self) -> bool {
        self.from != self.to && self.started.elapsed() < motion_time(SLIDING)
    }
}

pub struct Bar {
    pub native: isize,
    pub look: Look,
    pub work: Work,
    pub translation: Translation,
    pub wishes: Sender<Wish>,
    pub state: Option<State>,
    pub facts: Facts,
    pub programs: Vec<Program>,
    pub pictures: Pictures,
    pub windows_pins: Vec<Link>,
    pub(super) pins_changed: Option<Option<SystemTime>>,
    pub pieces: Pieces,
    pub spots: Spots,
    pub tones: Vec<u32>,
    pub regions: Vec<Region>,
    pub spot_inks: HashMap<Spot, u32>,
    pub inks: [u32; 3],
    pub music: Option<Music>,
    pub kind: Kind,
    pub playing: Option<Entity<Playing>>,
    pub sleeve: Option<Sleeve>,
    pub note: Option<SharedString>,
    pub hint: Option<(SharedString, Pixels)>,
    pub pointer: Option<Pixels>,
    pub centers: Vec<(usize, Pixels)>,
    pub swell: Slide,
    pub reveal: Slide,
    pub is_hovered: bool,
    pub menu: Option<WindowHandle<Menu>>,
    pub menu_at: Pixels,
    pub menu_of: Option<usize>,
    pub before: isize,
    pub over: Option<(usize, Task<()>)>,
    pub is_plain: bool,
    pub(super) is_shown: bool,
    pub(super) song: Option<(String, u64)>,
    pub(super) keeper: Option<Keeper>,
    pub(super) keys: Option<(WinKeys, Task<()>)>,
    pub(super) cut: Vec<Area>,
    pub(super) background: WindowBackgroundAppearance,
    pub(super) _states: Option<Task<()>>,
    pub(super) _facts: Option<Task<()>>,
    pub(super) _programs: Option<Task<()>>,
    pub(super) _tones: Option<Task<()>>,
    pub(super) _music: Option<Task<()>>,
    pub(super) _heard: Option<Task<()>>,
    pub(super) _hiding: Option<Task<()>>,
    pub(super) _note: Option<Task<()>>,
    pub(super) _playing: Option<Subscription>,
}

fn translation_of(look: &Look) -> Translation {
    use_theme(&look.theme);
    let translation = Translation::choose(Some(&look.language));
    use_script(translation.selected);
    translation
}

impl Bar {
    pub fn new(look: Look, wishes: Sender<Wish>, window: &mut Window, _: &mut Context<Self>) -> Self {
        let translation = translation_of(&look);
        let kind = look.settings.style.music.kind;
        Self {
            native: native_window(window).unwrap_or_default(),
            look,
            work: Work::default(),
            translation,
            wishes,
            state: None,
            facts: Facts::default(),
            programs: Vec::new(),
            pictures: Pictures::default(),
            windows_pins: Vec::new(),
            pins_changed: None,
            pieces: Pieces::default(),
            spots: Spots::default(),
            tones: Vec::new(),
            regions: Vec::new(),
            spot_inks: HashMap::new(),
            inks: [0; 3],
            music: None,
            kind,
            playing: None,
            sleeve: None,
            note: None,
            hint: None,
            pointer: None,
            centers: Vec::new(),
            swell: Slide::at(0.),
            reveal: Slide::at(1.),
            is_hovered: false,
            menu: None,
            menu_at: px(0.),
            menu_of: None,
            before: 0,
            over: None,
            is_plain: has_contrast_theme(),
            is_shown: false,
            song: None,
            keeper: None,
            keys: None,
            cut: Vec::new(),
            background: WindowBackgroundAppearance::Transparent,
            _states: None,
            _facts: None,
            _programs: None,
            _tones: None,
            _music: None,
            _heard: None,
            _hiding: None,
            _note: None,
            _playing: None,
        }
    }

    pub fn style(&self) -> &BarStyle {
        &self.look.settings.style
    }

    pub fn text(&self, name: &str) -> SharedString {
        self.translation.get(name)
    }

    pub fn start(&mut self, cx: &mut Context<Self>) {
        let (sender, states) = async_channel::unbounded();
        self.keeper = Keeper::start(move |state| {
            let _ = sender.try_send(state);
        });
        self._states = Some(cx.spawn(async move |this, cx| {
            while let Ok(state) = states.recv().await {
                if this.update(cx, |this, cx| this.take_state(state, cx)).is_err() {
                    return;
                }
            }
        }));
        self.update_keeper();
        self.restart(cx);
    }

    pub fn rest(&mut self, cx: &mut App) -> Option<Keeper> {
        (self._states, self._music, self.music, self.keys) = (None, None, None, None);
        if let Some(menu) = self.menu.take() {
            cx.defer(move |cx| {
                let _ = menu.update(cx, |_, window, _| window.remove_window());
            });
        }
        self.keeper.take()
    }

    pub fn look_again(&self) {
        if let Some(keeper) = &self.keeper {
            keeper.look();
        }
    }

    pub fn take_word(&mut self, word: Word, window: &mut Window, cx: &mut Context<Self>) {
        match word {
            Word::Work(work) => self.work = work,
            Word::Look(look) => {
                let is_new = self.look != *look;
                let old = std::mem::replace(&mut self.look, *look);
                if old.theme != self.look.theme || old.language != self.look.language {
                    self.translation = translation_of(&self.look);
                }
                let (old, new) = (&old.settings.style, &self.look.settings.style);
                if old.music.kind != new.music.kind {
                    self.kind = new.music.kind;
                }
                if old.shape != new.shape {
                    self.centers.clear();
                    self.spots.clear();
                }
                if new.behavior.space == Space::Hide && !self.is_hovered {
                    self.hide_later(cx);
                } else {
                    self.reveal.go(1.);
                }
                self.is_plain = has_contrast_theme();
                self.update_background(window);
                self.update_keeper();
                self.settle(cx);
                self.restart(cx);
                if is_new {
                    self.show_resting_music(cx);
                }
            }
        }
        cx.notify();
    }

    fn update_background(&mut self, window: &Window) {
        let front = self.state.as_ref().map(|state| state.front).unwrap_or_default();
        let wanted = if self.fill(front) == Fill::Glass {
            WindowBackgroundAppearance::Blurred
        } else {
            WindowBackgroundAppearance::Transparent
        };
        if self.background != wanted {
            self.background = wanted;
            window.set_background_appearance(wanted);
        }
    }

    pub fn fill(&self, front: Front) -> Fill {
        let is_lifted = self.state.as_ref().is_some_and(|state| state.is_lifted);
        used_fill(&self.style().color, front, is_lifted, self.is_plain)
    }

    pub fn is_clear(&self) -> bool {
        self.fill(self.state.as_ref().map(|state| state.front).unwrap_or_default()) == Fill::Clear
    }

    pub fn paint_of(&mut self, spot: Spot, made: &Surface) -> Paint {
        if !self.is_clear() {
            return paint_at(&self.style().color, made, None, 0);
        }
        let last = self.spot_inks.get(&spot).copied().unwrap_or_default();
        let paint = paint_at(&self.style().color, made, self.spots.place(spot), last);
        self.spot_inks.insert(spot, paint.ink);
        paint
    }

    fn take_state(&mut self, state: State, cx: &mut Context<Self>) {
        let was_seen = self.is_seen();
        let is_new = self.state.as_ref().is_none_or(|known| known.active != state.active);
        self.state = Some(state);
        self.settle(cx);
        if was_seen != self.is_seen() {
            self.restart(cx);
        } else if is_new && was_seen {
            self.read_programs(cx);
        }
        cx.notify();
    }

    pub fn is_seen(&self) -> bool {
        self.state.as_ref().is_some_and(|state| !state.is_covered && state.is_awake)
    }

    pub fn room(&self) -> f32 {
        let shape = &self.style().shape;
        HINT_ROOM + shape.icon_side() * (self.growth() - 1.)
    }

    pub fn growth(&self) -> f32 {
        let is_glass = self.fill(Front::Window) == Fill::Glass;
        if is_glass || !overlay::animations_enabled() { 1. } else { self.style().shape.largest_growth() }
    }

    fn settle(&mut self, cx: &mut Context<Self>) {
        let Some(state) = &self.state else {
            return;
        };
        let room = (self.room() * state.scale).round() as i32;
        let area = height_room(state.shelf, self.style().shape.edge, room);
        let (native, is_seen, was_shown) = (self.native, self.is_seen(), self.is_shown);
        self.is_shown = is_seen;
        cx.spawn(async move |_, _| {
            if is_seen {
                let _ = bar::put(native, area);
            }
            if is_seen != was_shown {
                bar::show(native, is_seen);
            }
        })
        .detach();
    }

    pub fn hides(&self) -> bool {
        let is_blocked = self.state.as_ref().is_some_and(|state| state.is_blocked);
        self.style().behavior.space == Space::Hide && !is_blocked
    }

    pub fn update_keeper(&self) {
        let style = self.style();
        let edge = style.shape.edge;
        let Some(keeper) = &self.keeper else {
            return;
        };
        keeper.apply(Wanted {
            edge,
            thickness: style.shape.space(),
            reserves: style.behavior.space == Space::Reserve,
            screen: self.look.settings.screen.clone(),
            bar: self.native,
            is_shown: true,
            hides_windows: self.look.settings.hides_windows,
            above: self.look.settings.above.clone(),
            ..Wanted::default()
        });
    }

    fn pills(&self) -> impl Iterator<Item = Area> {
        let scale = self.state.as_ref().map_or(1., |state| state.scale);
        let pieces = self.pieces.all().into_iter().filter(|piece| piece.pill.is_some());
        pieces.map(move |piece| native(&piece, scale))
    }

    pub fn measured(&mut self, cx: &mut Context<Self>) {
        if self.spots.have_moved() {
            cx.notify();
        }
        let Some(state) = &self.state else {
            return;
        };
        let scale = state.scale;
        let mut cut: Vec<_> = self.pieces.all().iter().map(|piece| native(piece, scale)).collect();
        if self.reveal.now() < 0.02 {
            let room = (self.room() * scale).round() as i32;
            let is_top = self.style().shape.edge == Edge::Top;
            let top = if is_top { 0 } else { room + state.shelf.height - HIDDEN_LINE };
            let line = |piece: Area| Area { top, height: HIDDEN_LINE, corner: 0, ..piece };
            cut = self.pills().map(line).collect();
        }
        if self.cut == cut {
            return;
        }
        self.cut = cut.clone();
        let native = self.native;
        cx.spawn(async move |this, cx| {
            let _ = bar::cut(native, &cut);
            let _ = this.update(cx, |_, cx| cx.notify());
        })
        .detach();
    }

    pub fn hover(&mut self, is_hovered: bool, cx: &mut Context<Self>) {
        self.is_hovered = is_hovered;
        if is_hovered {
            self._hiding = None;
            self.reveal.go(1.);
            self.swell.go(1.);
        } else {
            self.hint = None;
            self.swell.go(0.);
            self.hide_later(cx);
        }
        cx.notify();
    }

    fn hide_later(&mut self, cx: &mut Context<Self>) {
        if !self.hides() {
            return;
        }
        let wait = Duration::from_millis(u64::from(self.style().behavior.hides_after));
        self._hiding = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(wait).await;
                let is_done = this.update(cx, |this, cx| {
                    if !this.hides() || this.is_hovered {
                        return true;
                    }
                    if this.menu.is_some() {
                        return false;
                    }
                    this.reveal.go(0.);
                    this.update_keeper();
                    cx.notify();
                    true
                });
                if is_done.unwrap_or(true) {
                    return;
                }
            }
        }));
    }

    pub fn say_missing(&mut self, name: &str, cx: &mut Context<Self>) {
        let text = self.text("taskbar.missing").replace("{name}", name);
        self.note = Some(text.into());
        self._note = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(NOTE_TIME).await;
            let _ = this.update(cx, |this, cx| {
                this.note = None;
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn watch_keys(&mut self, cx: &mut Context<Self>) {
        if !self.look.settings.hides_windows || !self.is_seen() {
            self.keys = None;
            return;
        }
        if self.keys.is_some() {
            return;
        }
        let (sender, pressed) = async_channel::unbounded();
        let keys = WinKeys::start(move |key| {
            let _ = sender.try_send(key);
        });
        self.keys = keys.map(|keys| {
            let task = cx.spawn(async move |this, cx| {
                while let Ok(key) = pressed.recv().await {
                    if this.update(cx, |this, cx| this.take_key(key, cx)).is_err() {
                        return;
                    }
                }
            });
            (keys, task)
        });
    }

    fn restart(&mut self, cx: &mut Context<Self>) {
        self.watch_keys(cx);
        if !self.is_seen() {
            (self._facts, self._programs, self._tones) = (None, None, None);
            self.rest_music();
            (self.playing, self._playing) = (None, None);
            return;
        }
        self.read_facts(cx);
        self.read_programs(cx);
        self.read_tones(cx);
        self.follow_players(cx);
        self.follow_music(cx);
    }

}
