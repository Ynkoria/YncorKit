mod engine;
mod kept;
mod stills;
mod voices;

use yncorkit_video::media::MediaSession;
use yncorkit_video::canvas::{Canvas, whole};
use yncorkit_video::reader::ticks;
use yncorkit_video::{Picture, Result, clock_of, frame_at, shrunk};
use yncorkit_video::device::Device;
use crate::Film;
use engine::Engine;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread::Builder;
use std::time::{Duration, Instant};
use stills::{Stills, Target};
use voices::Voices;

const PACE: Duration = Duration::from_millis(7);
const IDLE: Duration = Duration::from_millis(60);
const REST: Duration = Duration::from_secs(1);
const MOST_IDLE: u32 = 20;
const UNUSED: Duration = Duration::from_secs(10);
const SETTLED: Duration = Duration::from_millis(150);

pub struct Shown {
    pub frame: u64,
    pub is_playing: bool,
    pub picture: Option<Picture>,
}

enum Order {
    Film(Film, u64),
    Play(bool),
    GoTo(u64),
    Close,
}

pub struct Player {
    orders: Sender<Order>,
}

impl Player {
    pub fn open(room: (u32, u32), show: impl Fn(Result<Shown>) + Send + 'static) -> Result<Self> {
        let (orders, receiver) = channel();
        Builder::new().name("player".to_owned()).spawn(move || {
            let played = MediaSession::open().and_then(|_session| {
                Stage::open(room)?.run(&receiver, &|shown| show(Ok(shown)))
            });
            if let Err(error) = played {
                show(Err(error));
            }
        })?;
        Ok(Self { orders })
    }

    pub fn change(&self, film: Film, frame: u64) {
        let _ = self.orders.send(Order::Film(film, frame));
    }

    pub fn play(&self, is_on: bool) {
        let _ = self.orders.send(Order::Play(is_on));
    }

    pub fn go_to(&self, frame: u64) {
        let _ = self.orders.send(Order::GoTo(frame));
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        let _ = self.orders.send(Order::Close);
    }
}

struct Stage {
    engine: Engine,
    voices: Voices,
    canvas: Canvas,
    room: (u32, u32),
    stills: Option<Stills>,
    moved: Instant,
    film: Option<Film>,
    index: usize,
    wish: Option<u64>,
    is_playing: bool,
    is_starting: bool,
}

impl Stage {
    fn open(room: (u32, u32)) -> Result<Self> {
        let device = Device::first()?;
        Ok(Self {
            engine: Engine::picture(&device)?,
            voices: Voices::new(),
            canvas: Canvas::new(device.clone()),
            room,
            stills: Some(Stills::new(device, room)),
            moved: Instant::now(),
            film: None,
            index: 0,
            wish: None,
            is_playing: false,
            is_starting: false,
        })
    }

    fn run(mut self, orders: &Receiver<Order>, show: &dyn Fn(Shown)) -> Result<()> {
        let mut idle = 0;
        loop {
            let is_busy = self.is_playing || self.is_waiting();
            let pause = if self.is_looking() {
                Duration::ZERO
            } else if is_busy {
                idle = 0;
                PACE
            } else if idle < MOST_IDLE {
                idle += 1;
                IDLE
            } else {
                REST
            };
            let mut order = match orders.recv_timeout(pause) {
                Ok(order) => {
                    idle = 0;
                    Some(order)
                }
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return Ok(()),
            };
            while let Some(next) = order {
                if !self.follow(next, show)? {
                    return Ok(());
                }
                order = orders.try_recv().ok();
            }
            self.go_on(show)?;
        }
    }

    fn is_waiting(&self) -> bool {
        self.wish.is_some() || self.is_seeking()
    }

    fn follow(&mut self, order: Order, show: &dyn Fn(Shown)) -> Result<bool> {
        match order {
            Order::Film(film, frame) => {
                self.film = Some(film);
                self.move_to(frame);
            }
            Order::GoTo(frame) => self.move_to(frame),
            Order::Play(is_on) => {
                self.is_playing = is_on;
                self.is_starting = is_on;
                let frame = self.frame();
                if is_on {
                    self.stills.iter_mut().for_each(Stills::stop);
                } else {
                    self.pause()?;
                    self.move_to(frame);
                }
                show(Shown { frame, is_playing: is_on, picture: None });
            }
            Order::Close => return Ok(false),
        }
        Ok(true)
    }

    fn go_on(&mut self, show: &dyn Fn(Shown)) -> Result<()> {
        self.show_still(show);
        let is_settled = !self.is_looking() && self.moved.elapsed() >= SETTLED;
        if let Some(frame) = self.wish.filter(|_| self.is_playing || self.stills.is_none() || is_settled) {
            self.seek(frame)?;
        }
        if self.moved.elapsed() >= UNUSED && !self.is_looking() {
            self.stills.iter_mut().for_each(Stills::rest);
        }
        let is_shown = self.is_playing || self.stills.is_none();
        if let Some(size) = self.engine.new_frame().filter(|_| is_shown) {
            let size = shrunk(size, self.room);
            let drawn = self.canvas.drawn(size)?;
            self.engine.draw(&drawn, whole(size))?;
            let picture = self.canvas.copy(&drawn, size)?;
            let (frame, is_playing) = (self.frame(), self.is_playing);
            show(Shown { frame, is_playing, picture: Some(picture) });
        }
        if self.wish.is_none() {
            self.play_on()?;
            self.pass_the_end(show)?;
        }
        Ok(())
    }

    fn is_looking(&self) -> bool {
        self.stills.as_ref().is_some_and(Stills::is_looking)
    }

    fn move_to(&mut self, frame: u64) {
        self.wish = Some(frame);
        self.moved = Instant::now();
        let film = self.film.as_ref().filter(|_| !self.is_playing);
        let Some((film, stills)) = film.zip(self.stills.as_mut()) else {
            return;
        };
        if let Some((index, source)) = film.find(frame) {
            let piece = &film.pieces[index];
            let (time, length) = (piece.middle_of(source), clock_of(1, piece.rate));
            stills.look_for(Target { path: piece.path.clone(), time: ticks(time), length: ticks(length) });
        }
    }

    fn show_still(&mut self, show: &dyn Fn(Shown)) {
        let Some(stills) = &mut self.stills else {
            return;
        };
        match stills.step(&mut self.canvas) {
            Ok(Some(picture)) => {
                show(Shown { frame: self.frame(), is_playing: self.is_playing, picture: Some(picture) });
            }
            Ok(None) => {}
            Err(_) => self.stills = None,
        }
    }

    fn is_seeking(&self) -> bool {
        self.engine.is_seeking() || !self.voices.is_ready()
    }

    fn pause(&self) -> Result<()> {
        self.engine.pause()?;
        self.voices.play(false)
    }

    fn play_on(&mut self) -> Result<()> {
        if !self.is_playing || self.is_seeking() {
            return Ok(());
        }
        if self.is_starting {
            self.is_starting = false;
            self.engine.play()?;
            return self.voices.play(true);
        }
        self.voices.follow(self.engine.time())
    }

    fn seek(&mut self, frame: u64) -> Result<()> {
        let film = self.film.as_ref();
        let Some((film, (index, source))) = film.and_then(|film| Some((film, film.find(frame)?))) else {
            self.wish = None;
            return Ok(());
        };
        let piece = &film.pieces[index];
        let place = piece.middle_of(source);
        self.engine.load(&piece.path)?;
        self.voices.load(&piece.tracks)?;
        if !self.engine.is_ready() || self.is_seeking() {
            return Ok(());
        }
        self.pause()?;
        self.engine.go_to(place, piece.pace(), piece.volume(None))?;
        self.voices.go_to(place, piece.pace(), &piece.tracks)?;
        self.is_starting = self.is_playing;
        self.index = index;
        self.wish = None;
        Ok(())
    }

    fn frame(&self) -> u64 {
        if let Some(wish) = self.wish {
            return wish;
        }
        let film = self.film.as_ref();
        film.and_then(|film| {
            let piece = film.pieces.get(self.index)?;
            let source = frame_at(self.engine.time(), piece.rate);
            Some(film.frame_of(self.index, source))
        })
        .unwrap_or(0)
    }

    fn pass_the_end(&mut self, show: &dyn Fn(Shown)) -> Result<()> {
        let Some(film) = self.film.as_ref().filter(|_| self.is_playing) else {
            return Ok(());
        };
        let Some(piece) = film.pieces.get(self.index) else {
            return Ok(());
        };
        let is_over = self.engine.time() >= piece.ends_at() || self.engine.is_over();
        if !is_over || self.is_starting || self.engine.is_seeking() {
            return Ok(());
        }
        if let Some(next) = film.pieces.get(self.index + 1) {
            let goes_on = piece.goes_on_in(next) && !self.engine.is_over();
            self.wish = (!goes_on).then(|| film.start_of(self.index + 1));
            self.index += 1;
            return Ok(());
        }
        let frame = film.last();
        self.is_playing = false;
        self.pause()?;
        self.move_to(frame);
        show(Shown { frame, is_playing: false, picture: None });
        Ok(())
    }
}
