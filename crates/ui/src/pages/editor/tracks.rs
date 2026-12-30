use crate::main_window::{Editor, MainWindow, frame_text, written};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use std::sync::Arc;
use yncorkit_editor::Piece;
use yncorkit_video::{SoundKind, WAVE_PACE};

pub const LABELS: f32 = 140.;
pub const RULER: f32 = 20.;
pub const STRIP: f32 = 52.;
pub const WAVE: f32 = 34.;
pub const SPACE: f32 = 5.;

const STEPS: [u64; 12] = [1, 2, 5, 10, 15, 30, 60, 120, 300, 600, 1800, 3600];
const PARTS: [u64; 6] = [1, 2, 5, 10, 15, 30];
const MOST_MARKS: f32 = 10.;
const BAR: f32 = 3.;

impl MainWindow {
    pub fn track_labels(&self, editor: &Editor, cx: &mut Context<Self>) -> Div {
        let sounds: Vec<_> = editor.film.kinds().into_iter().enumerate().map(|(index, kind)| {
            let is_muted = editor.film.is_muted(kind);
            let icon = if is_muted { icon!("sound-off") } else { icon!("sound") };
            let name = self.text(if is_muted { "editor.unmute" } else { "editor.mute" });
            let mute = icon_button(("mute", index), icon, name.clone())
                .h(px(26.))
                .tooltip(move |_, cx| hint(name.clone(), cx))
                .on_click(cx.listener(move |this, _, _, cx| this.mute_film(kind, cx)));
            label(WAVE, self.track_name(kind)).child(mute)
        }).collect();
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(SPACE))
            .w(px(LABELS))
            .child(div().h(px(RULER)))
            .child(label(STRIP, self.text("video.picture")))
            .children(sounds)
    }
}

fn label(height: f32, text: SharedString) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(6.))
        .h(px(height))
        .pl(px(10.))
        .pr(px(4.))
        .rounded(corner_size(6.))
        .bg(shade(0x0c))
        .child(div().min_w_0().truncate().text_size(font_size(12.5)).child(text))
}

pub fn ruler(editor: &Editor) -> Div {
    let film = &editor.film;
    let length = film.length().max(1) as f32;
    let (first, last) = editor.seen();
    let step = mark_step(last - first, film.rate);
    let marks = (first / step * step..last).step_by(step as usize).map(|frame| {
        let text = if step.is_multiple_of(film.rate.into()) {
            written(film.clock(frame), true)
        } else {
            frame_text(frame, film.rate)
        };
        div()
            .absolute()
            .left(relative(frame as f32 / length))
            .h_full()
            .pl(px(4.))
            .border_l_1()
            .border_color(line_color())
            .whitespace_nowrap()
            .text_size(font_size(11.))
            .text_color(rgb(muted_color()))
            .child(text)
    });
    div().relative().h(px(RULER)).overflow_hidden().children(marks)
}

fn mark_step(seen: u64, rate: u32) -> u64 {
    let rate = u64::from(rate.max(1));
    let parts = PARTS.into_iter().filter(|part| *part < rate && rate.is_multiple_of(*part));
    let steps = parts.chain(STEPS.map(|seconds| seconds * rate));
    let fits = |step: &u64| seen as f32 / *step as f32 <= MOST_MARKS;
    steps.into_iter().find(fits).unwrap_or(STEPS[STEPS.len() - 1] * rate)
}

pub fn wave_row(editor: &Editor, kind: Option<SoundKind>) -> Div {
    let length = editor.film.length().max(1) as f32;
    let pieces = editor.film.pieces.iter().map(|piece| {
        let part = editor.film.length_of(piece) as f32 / length;
        wave_view(editor, piece, kind).w(relative(part))
    });
    div().flex().h(px(WAVE)).children(pieces)
}

fn wave_view(editor: &Editor, piece: &Piece, kind: Option<SoundKind>) -> Div {
    let track = piece.tracks.iter().find(|track| track.kind == kind);
    let wave = track.and_then(|track| {
        let wave = editor.waves.get(track.path.as_ref())?.clone();
        let (first, last) = (piece.starts_at().as_secs_f32(), piece.ends_at().as_secs_f32());
        let volume = track.volume as f32 / 100.;
        Some(canvas(|_, _, _| (), move |bounds, (), window, _| {
            paint_wave(&wave, (first, last), volume, bounds, window);
        })
        .size_full())
    });
    div()
        .flex_shrink_0()
        .h_full()
        .overflow_hidden()
        .rounded(corner_size(6.))
        .border_1()
        .border_color(line_color())
        .when(track.is_some(), |view| view.bg(faded(highlight_color(), 0x12)))
        .children(wave)
}

fn paint_wave(
    wave: &Arc<Vec<u8>>,
    (first, last): (f32, f32),
    volume: f32,
    bounds: Bounds<Pixels>,
    window: &mut Window,
) {
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let seen = window.content_mask().bounds.intersect(&bounds);
    let begin = f32::from(seen.origin.x - bounds.origin.x).max(0.);
    let end = begin + f32::from(seen.size.width);
    let place = |x: f32| ((first + (last - first) * x / width.max(1.)) * WAVE_PACE as f32) as usize;
    let color = rgb(if volume > 0. { highlight_color() } else { muted_color() });
    let bars = (begin / BAR) as usize..(end / BAR).ceil() as usize;
    for bar in bars {
        let x = bar as f32 * BAR;
        let from = place(x).min(wave.len());
        let until = place(x + BAR).max(from + 1).min(wave.len());
        let level = wave[from..until].iter().copied().max().unwrap_or(0);
        let shown = if volume > 0. { volume } else { 1. };
        let tall = (f32::from(level) / 255. * shown).sqrt() * (height - 6.);
        let tall = tall.max(1.);
        let corner = bounds.origin + point(px(x), px((height - tall) / 2.));
        window.paint_quad(fill(Bounds::new(corner, size(px(BAR - 1.), px(tall))), color));
    }
}

#[cfg(test)]
mod tests {
    use super::mark_step;

    #[test]
    fn marks_stay_readable() {
        assert_eq!(mark_step(9, 60), 1);
        assert_eq!(mark_step(45, 60), 5);
        assert_eq!(mark_step(7 * 60, 60), 60);
        assert_eq!(mark_step(240 * 30, 30), 30 * 30);
        assert_eq!(mark_step(100_000 * 60, 60), 3600 * 60);
    }
}
