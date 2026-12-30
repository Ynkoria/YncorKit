mod corners;
mod drawing;
mod frame;
mod hearing;
mod pane;
mod part;
mod preview;
mod stills;

pub use part::Half;
pub use preview::DecorPreview;
pub use stills::DecorStills;

use super::link::Look;
use super::settings::{AtRest, MusicStyle, Saving, Tint};
use super::tints::sleeve_of;
use crate::wheel::Playing;
use corners::CornerScene;
use drawing::Piece;
use frame::FrameScene;
use gpui::*;
use part::Part;
use std::time::Duration;
use yncorkit_audio::Ear;
use yncorkit_platform::bar::{Edge, Keeper, State, Wanted, has_contrast_theme};
use yncorkit_platform::load::{battery, saves_power};
use yncorkit_platform::overlay;

const POWER_LOOK: Duration = Duration::from_secs(5);

pub struct Decor {
    look: Look,
    keeper: Option<Keeper>,
    state: Option<State>,
    saves_power: bool,
    is_plain: bool,
    parts: [Part; 2],
    corners: CornerScene,
    frame: FrameScene,
    ear: Option<Ear>,
    playing: Option<(Entity<Playing>, Subscription)>,
    cover: Option<[u32; 3]>,
    known_cover: usize,
    _states: Option<Task<()>>,
    _heard: Option<Task<()>>,
    _power: Option<Task<()>>,
}

impl Decor {
    pub fn new(look: Look, cx: &mut Context<Self>) -> Self {
        let (sender, states) = async_channel::unbounded();
        let keeper = Keeper::start(move |state| {
            let _ = sender.try_send(state);
        });
        let states = cx.spawn(async move |this, cx| {
            while let Ok(state) = states.recv().await {
                if this.update(cx, |this, cx| this.take_state(state, cx)).is_err() {
                    return;
                }
            }
        });
        let decor = Self {
            look,
            keeper,
            state: None,
            saves_power: is_saving(),
            is_plain: is_plain(),
            parts: Default::default(),
            corners: CornerScene::default(),
            frame: FrameScene::default(),
            ear: None,
            playing: None,
            cover: None,
            known_cover: 0,
            _states: Some(states),
            _heard: None,
            _power: Some(cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor().timer(POWER_LOOK).await;
                    let now = cx.background_spawn(async { (is_saving(), is_plain()) }).await;
                    let is_there = this.update(cx, |this, cx| {
                        if (this.saves_power, this.is_plain) != now {
                            (this.saves_power, this.is_plain) = now;
                            this.restart(cx);
                        }
                    });
                    if is_there.is_err() {
                        return;
                    }
                }
            })),
        };
        decor.update_keeper();
        decor
    }

    pub fn show(&mut self, look: Look, cx: &mut Context<Self>) {
        if self.look != look {
            self.look = look;
            self.is_plain = is_plain();
            self.update_keeper();
            Half::ALL.into_iter().for_each(|half| self.wake_resting(half));
            self.restart(cx);
        }
    }

    pub fn close(&mut self, cx: &mut Context<Self>) -> Option<Keeper> {
        (self._states, self._heard, self._power) = (None, None, None);
        self.parts.iter_mut().for_each(|part| part.close(cx));
        (self.ear, self.playing) = (None, None);
        self.keeper.take()
    }

    fn update_keeper(&self) {
        let (settings, is_shown) = (&self.look.settings, !self.is_plain);
        let walls = if is_shown { frame::walls(&settings.frame) } else { Default::default() };
        if let Some(keeper) = &self.keeper {
            keeper.apply(Wanted {
                edge: Edge::Top,
                thickness: 1.,
                walls,
                screen: settings.screen.clone(),
                is_shown: true,
                ..Wanted::default()
            });
        }
    }

    fn take_state(&mut self, state: State, cx: &mut Context<Self>) {
        let was_seen = self.is_seen();
        self.state = Some(state);
        if was_seen != self.is_seen() {
            self.restart(cx);
        }
    }

    fn is_seen(&self) -> bool {
        self.state.as_ref().is_some_and(|state| !state.is_covered && state.is_awake)
    }

    fn music(&self, half: Half) -> &MusicStyle {
        match half {
            Half::Corners => &self.look.settings.corners.music,
            Half::Frame => &self.look.settings.frame.music,
        }
    }

    fn wake_resting(&mut self, half: Half) {
        if self.music(half).at_rest == AtRest::Stay {
            self.parts[half as usize].hearing.woke();
        }
    }

    fn is_wanted(&self, half: Half) -> bool {
        let settings = &self.look.settings;
        let is_on = match half {
            Half::Corners => settings.corners.enabled && settings.corners.open().next().is_some(),
            Half::Frame => settings.frame.enabled && settings.frame.sides.contains(&true),
        };
        let is_saved = self.saves_power && self.music(half).on_battery == Saving::Off;
        is_on && !is_saved && !self.is_plain && self.is_seen()
    }

    fn restart(&mut self, cx: &mut Context<Self>) {
        self.update_keeper();
        let wanted = Half::ALL.map(|half| self.is_wanted(half));
        for (half, is_wanted) in Half::ALL.into_iter().zip(wanted) {
            if !is_wanted {
                self.parts[half as usize].close(cx);
            }
        }
        self.follow_players(cx);
        if !wanted.contains(&true) {
            (self.ear, self._heard) = (None, None);
            return;
        }
        self.listen(cx);
        for half in Half::ALL.into_iter().filter(|half| wanted[*half as usize]) {
            self.play(half, cx);
        }
    }

    fn listen(&mut self, cx: &mut Context<Self>) {
        if self.ear.is_some() {
            return;
        }
        let (sender, heard) = async_channel::unbounded();
        self.ear = Some(Ear::open(move || {
            let _ = sender.try_send(());
        }));
        self._heard = Some(cx.spawn(async move |this, cx| {
            while heard.recv().await.is_ok() {
                let is_there = this.update(cx, |this, cx| {
                    for half in Half::ALL.into_iter().filter(|half| this.is_wanted(*half)).collect::<Vec<_>>() {
                        this.parts[half as usize].hearing.woke();
                        this.play(half, cx);
                    }
                });
                if is_there.is_err() {
                    return;
                }
            }
        }));
    }

    fn follow_players(&mut self, cx: &mut Context<Self>) {
        let reads = |half: &Half| self.is_wanted(*half) && self.reads_player(*half);
        if !Half::ALL.iter().any(reads) {
            self.playing = None;
            return;
        }
        if self.playing.is_some() {
            return;
        }
        let playing = cx.new(Playing::new);
        let watch = cx.observe(&playing, |this, playing, cx| {
            let picture = playing.read(cx).picture();
            let known = picture.as_ref().map_or(0, |picture| picture.id as usize);
            if this.known_cover != known {
                this.known_cover = known;
                this.cover = picture.and_then(|picture| sleeve_of(&picture.bytes)).map(|sleeve| sleeve.colors);
            }
        });
        self.playing = Some((playing, watch));
    }

    fn reads_player(&self, half: Half) -> bool {
        self.music(half).tint == Tint::Cover || half == Half::Frame && self.look.settings.frame.figure.reads_song()
    }

    fn song_place(&self, cx: &App) -> Option<f32> {
        let player = self.playing.as_ref()?.0.read(cx).first().filter(|player| !player.length.is_zero())?;
        Some(player.position.as_secs_f32() / player.length.as_secs_f32())
    }
}

fn is_saving() -> bool {
    battery().is_some_and(|battery| !battery.plugged_in) || saves_power() == Some(true)
}

fn is_plain() -> bool {
    has_contrast_theme() || !overlay::animations_enabled()
}
