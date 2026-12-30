use gpui::*;
use super::Editor;
use crate::main_window::MainWindow;
use yncorkit_editor::{Crop, Film, Piece};

const MOST_UNDONE: usize = 100;
const SMALLEST_CROP: f32 = 0.05;

impl Editor {
    fn change(&mut self, name: &'static str, change: impl FnOnce(&mut Film, &mut u64) -> bool) {
        let before = self.film.clone();
        if !change(&mut self.film, &mut self.frame) || self.film == before {
            return;
        }
        if !name.starts_with("volume") || self.last_change != Some(name) {
            self.done.push(before);
            if self.done.len() > MOST_UNDONE {
                self.done.remove(0);
            }
        }
        self.last_change = Some(name);
        self.undone.clear();
        self.message = None;
        self.show_film();
    }

    fn show_film(&mut self) {
        self.is_saved = false;
        self.frame = self.frame.min(self.film.last());
        if let Some(player) = &self.player {
            player.change(self.film.clone(), self.frame);
        }
    }

    fn step_back(&mut self, is_redo: bool) {
        let (from, to) = if is_redo {
            (&mut self.undone, &mut self.done)
        } else {
            (&mut self.done, &mut self.undone)
        };
        if let Some(film) = from.pop() {
            self.frame = self.frame * u64::from(film.rate) / u64::from(self.film.rate);
            to.push(std::mem::replace(&mut self.film, film));
            self.last_change = None;
            self.show_film();
        }
    }
}

impl MainWindow {
    pub fn change_film(
        &mut self,
        name: &'static str,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut Film, &mut u64) -> bool,
    ) {
        if let Some(editor) = &mut self.editor {
            editor.change(name, change);
            cx.notify();
        }
        self.look_closer(cx);
    }

    pub fn undo_film(&mut self, is_redo: bool, cx: &mut Context<Self>) {
        if let Some(editor) = &mut self.editor {
            editor.step_back(is_redo);
            cx.notify();
        }
        self.look_closer(cx);
    }

    pub fn split_film(&mut self, cx: &mut Context<Self>) {
        self.change_film("split", cx, |film, frame| film.split(*frame));
    }

    pub fn start_film_here(&mut self, cx: &mut Context<Self>) {
        self.change_film("start", cx, |film, frame| {
            let index = film.find(*frame).map_or(0, |(index, _)| index);
            let is_changed = film.start_here(*frame);
            *frame = film.start_of(index);
            is_changed
        });
    }

    pub fn end_film_here(&mut self, cx: &mut Context<Self>) {
        self.change_film("end", cx, |film, frame| film.end_here(*frame));
    }

    pub fn cut_piece(&mut self, cx: &mut Context<Self>) {
        self.change_film("remove", cx, |film, frame| {
            let index = film.find(*frame).map_or(0, |(index, _)| index);
            let is_changed = film.remove(index);
            *frame = film.start_of(index.min(film.pieces.len() - 1));
            is_changed
        });
    }

    pub fn shift_piece(&mut self, is_later: bool, cx: &mut Context<Self>) {
        self.change_film("shift", cx, |film, frame| {
            let index = film.find(*frame).map_or(0, |(index, _)| index);
            let target = film.shift(index, is_later);
            *frame = film.start_of(target.unwrap_or(index));
            target.is_some()
        });
    }

    pub fn change_piece(
        &mut self,
        name: &'static str,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut Piece),
    ) {
        self.change_film(name, cx, |film, frame| {
            let Some((index, place)) = film.find(*frame) else {
                return false;
            };
            change(&mut film.pieces[index]);
            *frame = film.frame_of(index, place);
            true
        });
    }

    pub fn join_film(&mut self, piece: Piece, cx: &mut Context<Self>) {
        self.change_film("join", cx, |film, frame| {
            film.join(piece);
            *frame = film.start_of(film.pieces.len() - 1);
            true
        });
    }

    pub fn end_crop(&mut self, cx: &mut Context<Self>) {
        let Some((first, last)) = self.editor.as_mut().and_then(|editor| editor.dragged.take())
        else {
            return;
        };
        let crop = crop_between(first, last);
        let is_big = crop.right - crop.left >= SMALLEST_CROP && crop.bottom - crop.top >= SMALLEST_CROP;
        if is_big {
            self.crop_film(Some(crop), cx);
        }
        cx.notify();
    }

    pub fn crop_film(&mut self, crop: Option<Crop>, cx: &mut Context<Self>) {
        self.change_film("crop", cx, |film, _| {
            film.crop = crop;
            true
        });
        if let Some(editor) = &mut self.editor {
            editor.is_cropping = false;
        }
    }
}

pub fn crop_between(first: Point<f32>, last: Point<f32>) -> Crop {
    Crop {
        left: first.x.min(last.x),
        top: first.y.min(last.y),
        right: first.x.max(last.x),
        bottom: first.y.max(last.y),
    }
}
