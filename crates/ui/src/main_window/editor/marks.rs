use gpui::*;
use std::time::Duration;
use super::{Editor, Tab, Trim};
use crate::main_window::{MainWindow, written};
use yncorkit_video::SoundKind;

pub const ZOOMS: usize = 21;

const FRAME_WIDE: f32 = 92.;
const WIDEST: f32 = 4_000_000.;
const USUAL_WIDTH: f32 = 900.;
const AHEAD: f32 = 0.1;

impl Editor {
    fn seen_width(&self) -> f32 {
        let width = f32::from(self.scroll.bounds().size.width);
        if width > 0. { width } else { USUAL_WIDTH }
    }

    pub fn scale(&self) -> f32 {
        let closest = (self.film.length() as f32 * FRAME_WIDE).min(WIDEST) / self.seen_width();
        closest.max(1.).powf(self.zoom.min(ZOOMS - 1) as f32 / (ZOOMS - 1) as f32)
    }

    pub fn frame_width(&self) -> f32 {
        self.seen_width() * self.scale() / self.film.length().max(1) as f32
    }

    pub fn seen(&self) -> (u64, u64) {
        let first = -f32::from(self.scroll.offset().x) / self.frame_width();
        let count = (self.seen_width() / self.frame_width()).ceil();
        let first = first.max(0.) as u64;
        (first, (first + count as u64 + 1).min(self.film.length()))
    }

    pub fn follow_mark(&self) {
        let place = self.frame_width() * self.frame as f32;
        let shown = place + f32::from(self.scroll.offset().x);
        if !(0. ..=self.seen_width() - self.frame_width().min(FRAME_WIDE)).contains(&shown) {
            self.scroll_to(place - self.seen_width() * AHEAD);
        }
    }

    fn center_mark(&self) {
        self.scroll_to(self.frame_width() * self.frame as f32 - self.seen_width() / 2.);
    }

    fn scroll_to(&self, wanted: f32) {
        let most = (self.seen_width() * (self.scale() - 1.)).max(0.);
        self.scroll.set_offset(point(px(-wanted.clamp(0., most)), px(0.)));
    }
}

impl MainWindow {
    pub fn zoom_film(&mut self, zoom: usize, cx: &mut Context<Self>) {
        if let Some(editor) = &mut self.editor {
            editor.zoom = zoom.min(ZOOMS - 1);
            editor.center_mark();
            cx.notify();
        }
        self.look_closer(cx);
    }

    pub fn show_tab(&mut self, tab: Tab, cx: &mut Context<Self>) {
        if let Some(editor) = &mut self.editor {
            editor.tab = tab;
            cx.notify();
        }
    }

    pub fn toggle_loop(&mut self, cx: &mut Context<Self>) {
        if let Some(editor) = &mut self.editor {
            editor.is_looping = !editor.is_looping;
            cx.notify();
        }
    }

    pub fn end_trim(&mut self, cx: &mut Context<Self>) {
        let Some(editor) = &mut self.editor else {
            return;
        };
        let Some(Trim { index, is_end, frame }) = editor.trim.take() else {
            return;
        };
        let place = editor.film.edge_at(index, frame);
        self.change_film("trim", cx, |film, frame| {
            let is_changed = film.stretch(index, is_end, place);
            *frame = if is_end { film.start_of(index + 1) - 1 } else { film.start_of(index) };
            is_changed
        });
        cx.notify();
    }

    pub fn mute_film(&mut self, kind: Option<SoundKind>, cx: &mut Context<Self>) {
        self.change_film("mute", cx, |film, _| {
            film.mute(kind, !film.is_muted(kind));
            true
        });
    }
}

pub fn frame_text(frame: u64, rate: u32) -> String {
    let rate = u64::from(rate.max(1));
    let digits = if rate > 100 { 3 } else { 2 };
    format!("{}:{:0digits$}", written(Duration::from_secs(frame / rate), true), frame % rate)
}

#[cfg(test)]
mod tests {
    use super::frame_text;

    #[test]
    fn a_time_ends_with_its_frame() {
        assert_eq!(frame_text(443, 60), "00:07:23");
        assert_eq!(frame_text(119, 120), "00:00:119");
        assert_eq!(frame_text(216_000, 60), "1:00:00:00");
    }
}
