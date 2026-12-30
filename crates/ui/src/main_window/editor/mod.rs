mod changes;
mod closer;
mod export;
mod marks;
mod pictures;
mod watching;
mod waves;

pub use changes::crop_between;
pub use marks::{ZOOMS, frame_text};
pub use watching::drawable;
use closer::Closer;
use export::Export;

use gpui::*;
use std::cell::Cell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use super::{MainWindow, Page};
use crate::feature::Feature;
use yncorkit_platform::journal;
use yncorkit_editor::{Film, Piece, Player, open};
use yncorkit_video::{Details, Level, Quality, RATES};

pub type Dragged = (Point<f32>, Point<f32>);
#[derive(Clone, Copy, PartialEq)]
pub enum Tab {
    Media,
    Sound,
    Picture,
    Output,
}

#[derive(Clone, Copy)]
pub struct Trim {
    pub index: usize,
    pub is_end: bool,
    pub frame: u64,
}

type Place = Rc<Cell<Bounds<Pixels>>>;

pub struct Editor {
    pub film: Film,
    pub name: SharedString,
    pub details: Details,
    pub tab: Tab,
    pub zoom: usize,
    pub is_looping: bool,
    pub trim: Option<Trim>,
    pub scroll: ScrollHandle,
    pub waves: HashMap<PathBuf, Arc<Vec<u8>>>,
    pub frame: u64,
    pub is_playing: bool,
    pub picture: Option<Arc<RenderImage>>,
    pub strips: HashMap<PathBuf, Arc<Image>>,
    pub closer: Closer,
    pub level: Level,
    pub rate: u32,
    pub quality: Quality,
    pub is_compatible: bool,
    pub is_cropping: bool,
    pub is_adding: bool,
    pub dragged: Option<Dragged>,
    pub stage: Place,
    pub export: Option<Arc<Export>>,
    pub message: Option<&'static str>,
    is_saved: bool,
    done: Vec<Film>,
    undone: Vec<Film>,
    last_change: Option<&'static str>,
    player: Option<Player>,
    _watching: Option<Task<()>>,
}

impl Editor {
    fn new(piece: Piece, details: Details) -> Self {
        let rate = RATES.into_iter().find(|rate| *rate >= piece.rate);
        let level = Level::keeping(details.width, details.height).max(Level::P1080);
        Self {
            name: piece.path.file_stem().unwrap_or_default().to_string_lossy().into_owned().into(),
            details,
            tab: Tab::Media,
            zoom: 0,
            is_looping: false,
            trim: None,
            scroll: ScrollHandle::new(),
            waves: HashMap::new(),
            film: Film::of(piece),
            frame: 0,
            is_playing: false,
            picture: None,
            strips: HashMap::new(),
            closer: Closer::default(),
            level,
            rate: rate.unwrap_or(RATES[RATES.len() - 1]),
            quality: Quality::Balanced,
            is_compatible: false,
            is_cropping: false,
            is_adding: false,
            dragged: None,
            stage: Place::default(),
            export: None,
            message: None,
            is_saved: false,
            done: Vec::new(),
            undone: Vec::new(),
            last_change: None,
            player: None,
            _watching: None,
        }
    }

    pub fn selected(&self) -> usize {
        self.film.find(self.frame).map_or(0, |(index, _)| index)
    }

    pub fn piece(&self) -> Option<&Piece> {
        self.film.pieces.get(self.selected())
    }

    fn is_in_use(&self) -> bool {
        (self.can_undo() && !self.is_saved) || self.export.is_some()
    }

    pub fn can_undo(&self) -> bool {
        !self.done.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.undone.is_empty()
    }
}

impl MainWindow {
    pub fn open_editor(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if !self.has(Feature::Editor) {
            return;
        }
        self.go_to(Page::Editor, cx);
        if let Some(editor) = self.editor.as_mut().filter(|editor| editor.is_in_use()) {
            editor.message = Some("editor.in_use");
            return;
        }
        self.with_details(path, cx, |this, piece, details, cx| {
            this.close_editor(cx);
            let path = piece.path.to_path_buf();
            this.read_waves(&piece, cx);
            this.editor = Some(Editor::new(piece, details));
            this.wake_editor(cx);
            this.read_strip(path, cx);
        });
    }

    pub fn close_editor(&mut self, cx: &mut Context<Self>) {
        self.rest_editor(cx);
        self.cancel_export();
        if let Some(editor) = self.editor.take() {
            for image in editor.strips.into_values() {
                image.remove_asset(cx);
            }
            editor.closer.close(cx);
        }
        self.refresh_videos(cx);
        cx.notify();
    }

    pub fn add_to_film(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.show_additions(false, cx);
        self.with_details(path, cx, |this, piece, _, cx| {
            let path = piece.path.to_path_buf();
            this.read_waves(&piece, cx);
            this.join_film(piece, cx);
            this.read_strip(path, cx);
        });
    }

    pub fn show_additions(&mut self, is_adding: bool, cx: &mut Context<Self>) {
        if let Some(editor) = &mut self.editor {
            editor.is_adding = is_adding;
            cx.notify();
        }
    }

    fn with_details(
        &mut self,
        path: PathBuf,
        cx: &mut Context<Self>,
        work: impl FnOnce(&mut Self, Piece, Details, &mut Context<Self>) + 'static,
    ) {
        let job = cx.background_spawn(async move { open(path) });
        cx.spawn(async move |this, cx| {
            let found = job.await;
            let _ = this.update(cx, |this, cx| {
                match found {
                    Ok((piece, details)) if piece.count > 0 => work(this, piece, details, cx),
                    Ok(_) => this.show_problem("editor.unreadable", cx),
                    Err(error) => {
                        journal::note(format_args!("Could not open the video: {error}"));
                        this.show_problem("editor.unreadable", cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
}
