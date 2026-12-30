use crate::main_window::{Editor, MainWindow, Trim, frame_text};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::tracks::{RULER, SPACE, STRIP, ruler, wave_row};
use yncorkit_editor::Piece;

const TIMELINE: &str = "editor_timeline";
const HANDLE: f32 = 9.;
const WIDE: f32 = 4.;

impl MainWindow {
    pub fn editor_timeline(&self, editor: &Editor, cx: &mut Context<Self>) -> Div {
        let tracks = div()
            .id("editor_tracks")
            .flex()
            .flex_1()
            .min_w_0()
            .overflow_x_scroll()
            .track_scroll(&editor.scroll)
            .on_scroll(cx.listener(|this, event: &ScrollEvent, _, cx| {
                this.wheel_on_film(event, cx);
            }))
            .child(self.track_area(editor, cx));
        panel()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(10.))
            .p(px(12.))
            .child(self.editor_tools(editor, cx))
            .child(
                div()
                    .flex()
                    .gap(px(8.))
                    .child(self.track_labels(editor, cx))
                    .child(tracks),
            )
    }

    fn track_area(&self, editor: &Editor, cx: &mut Context<Self>) -> Stateful<Div> {
        let length = editor.film.length().max(1) as f32;
        let selected = editor.selected();
        let pieces: Vec<_> = editor.film.pieces.iter().enumerate().map(|(index, piece)| {
            let part = editor.film.length_of(piece) as f32 / length;
            let view = piece_view(editor, piece, index).w(relative(part));
            view.when(index == selected, |view| {
                view.child(handle(index, false, cx)).child(handle(index, true, cx))
            })
        }).collect();
        let main = cx.weak_entity();
        let grip = held(TIMELINE, move |at, _, cx| {
            let _ = main.update(cx, |main, cx| main.point_at_film(at.x, cx));
        });
        div()
            .id(TIMELINE)
            .role(Role::Slider)
            .aria_label(frame_text(editor.frame, editor.film.rate))
            .tab_index(0)
            .relative()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(SPACE))
            .w(relative(editor.scale()))
            .cursor_pointer()
            .focus_visible(|style| style.bg(shade(0x10)))
            .child(grip)
            .child(ruler(editor))
            .child(div().flex().h(px(STRIP)).children(pieces))
            .children(editor.film.kinds().into_iter().map(|kind| wave_row(editor, kind)))
            .children(editor.trim.map(|trim| trim_view(editor, trim)))
            .child(mark(editor))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| this.end_trim(cx)))
            .on_mouse_up_out(MouseButton::Left, cx.listener(|this, _, _, cx| this.end_trim(cx)))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                this.press_on_film(&event.keystroke, cx);
            }))
    }

    fn point_at_film(&mut self, part: f32, cx: &mut Context<Self>) {
        let Some(editor) = &mut self.editor else {
            return;
        };
        let place = f64::from(part) * editor.film.length() as f64;
        if let Some(trim) = &mut editor.trim {
            trim.frame = place.round() as u64;
            return cx.notify();
        }
        self.move_film(place as u64, cx);
    }

    pub fn step_film(&mut self, is_later: bool, cx: &mut Context<Self>) {
        self.move_by(1, is_later, cx);
    }

    fn move_by(&mut self, step: u64, is_later: bool, cx: &mut Context<Self>) {
        self.pause_film(cx);
        if let Some(frame) = self.editor.as_ref().map(|editor| editor.frame) {
            self.move_film(if is_later { frame + step } else { frame.saturating_sub(step) }, cx);
        }
    }

    fn wheel_on_film(&mut self, event: &ScrollEvent, cx: &mut Context<Self>) {
        let Some(zoom) = self.editor.as_ref().map(|editor| editor.zoom) else {
            return;
        };
        if event.modifiers.control {
            let is_closer = event.delta.pixel_delta(px(20.)).y > px(0.);
            self.zoom_film(if is_closer { zoom + 1 } else { zoom.saturating_sub(1) }, cx);
            cx.stop_propagation();
        } else {
            let main = cx.entity();
            cx.defer(move |cx| main.update(cx, Self::look_closer));
        }
    }

    fn press_on_film(&mut self, keys: &Keystroke, cx: &mut Context<Self>) {
        let Some(editor) = &self.editor else {
            return;
        };
        let step = if keys.modifiers.shift { editor.film.rate.into() } else { 1 };
        let (selected, zoom) = (editor.selected(), editor.zoom);
        let next = editor.film.start_of(selected + 1);
        let start = editor.film.start_of(selected);
        let start = if start < editor.frame { start } else { editor.film.start_of(selected.saturating_sub(1)) };
        match keys.key.as_str() {
            "left" => self.move_by(step, false, cx),
            "right" => self.move_by(step, true, cx),
            "up" => self.move_film(start, cx),
            "down" => self.move_film(next, cx),
            "home" => self.move_film(0, cx),
            "end" => self.move_film(u64::MAX, cx),
            "i" => self.start_film_here(cx),
            "o" => self.end_film_here(cx),
            "+" | "=" => self.zoom_film(zoom + 1, cx),
            "-" => self.zoom_film(zoom.saturating_sub(1), cx),
            "space" => self.toggle_film(cx),
            "delete" => self.cut_piece(cx),
            "s" => self.split_film(cx),
            "z" if keys.modifiers.control => self.undo_film(keys.modifiers.shift, cx),
            _ => {}
        }
    }
}

fn mark(editor: &Editor) -> Div {
    let color = rgb(highlight_color());
    let length = editor.film.length().max(1) as f32;
    let width = editor.frame_width();
    let frame = (width >= WIDE).then(|| {
        div().absolute().top(px(RULER + SPACE)).h(px(STRIP)).w(px(width)).bg(faded(highlight_color(), 0x48))
    });
    div()
        .absolute()
        .top_0()
        .bottom_0()
        .left(relative(editor.frame as f32 / length))
        .ml(px(-1.))
        .w(px(2.))
        .bg(color)
        .shadow(glow(glow_color(), 0x90, 6.))
        .child(div().absolute().top_0().left(px(-4.)).size(px(10.)).rounded(px(3.)).bg(color))
        .children(frame)
}

fn handle(index: usize, is_end: bool, cx: &mut Context<MainWindow>) -> Div {
    let grip = div().w(px(2.)).h(px(16.)).rounded_full().bg(rgb(on_highlight()));
    let handle = div()
        .absolute()
        .top_0()
        .bottom_0()
        .flex()
        .items_center()
        .justify_center()
        .w(px(HANDLE))
        .bg(rgb(highlight_color()))
        .cursor_ew_resize()
        .child(grip)
        .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
            if let Some(editor) = &mut this.editor {
                hold(TIMELINE, window);
                let frame = editor.film.start_of(if is_end { index + 1 } else { index });
                editor.trim = Some(Trim { index, is_end, frame });
                cx.stop_propagation();
                cx.notify();
            }
        }));
    if is_end { handle.right_0() } else { handle.left_0() }
}

fn trim_view(editor: &Editor, trim: Trim) -> Div {
    let edge = editor.film.start_of(if trim.is_end { trim.index + 1 } else { trim.index });
    let length = editor.film.length().max(1) as f32;
    let (left, right) = (edge.min(trim.frame), edge.max(trim.frame));
    let is_shorter = (trim.frame < edge) == trim.is_end;
    let sign = if is_shorter { "−" } else { "+" };
    let moved = format!("{sign}{}", right - left);
    let label = div()
        .absolute()
        .top(px(4.))
        .left(px(4.))
        .px(px(6.))
        .rounded(corner_size(5.))
        .bg(rgb(surface_color()))
        .whitespace_nowrap()
        .text_size(font_size(11.5))
        .child(moved);
    let color = if is_shorter { rgba(0x000000b0) } else { faded(highlight_color(), 0x60) };
    div()
        .absolute()
        .top(px(RULER + SPACE))
        .h(px(STRIP))
        .left(relative(left as f32 / length))
        .w(relative((right - left) as f32 / length))
        .bg(color)
        .child(label)
}

fn piece_view(editor: &Editor, piece: &Piece, index: usize) -> Div {
    let is_selected = index == editor.selected();
    let strip = editor.strips.get(piece.path.as_ref()).map(|image| {
        let used = (piece.end - piece.start).max(1) as f32;
        img(image.clone())
            .absolute()
            .top_0()
            .left(relative(-(piece.start as f32) / used))
            .w(relative(piece.count as f32 / used))
            .h_full()
            .object_fit(ObjectFit::Fill)
    });
    let slots = slot_views(editor, piece, index);
    let color = if is_selected { rgb(highlight_color()).into() } else { line_color() };
    div()
        .relative()
        .flex_shrink_0()
        .h_full()
        .overflow_hidden()
        .rounded(corner_size(6.))
        .bg(shade(0x18))
        .children(strip)
        .children(slots)
        .child(
            div()
                .absolute()
                .size_full()
                .rounded(corner_size(6.))
                .border_2()
                .border_color::<Hsla>(color),
        )
}

fn slot_views(editor: &Editor, piece: &Piece, index: usize) -> Vec<Div> {
    let length = editor.film.length_of(piece) as f32;
    let views = editor.slots(index).into_iter().map(|slot| {
        let picture = slot.picture.map(|picture| {
            img(picture).size_full().object_fit(ObjectFit::Cover)
        });
        div()
            .absolute()
            .top_0()
            .h_full()
            .left(relative(slot.passed as f32 / length))
            .w(relative(slot.count as f32 / length))
            .overflow_hidden()
            .border_r_1()
            .border_color(rgba(0x00000060))
            .bg(rgb(0x18181a))
            .children(picture)
    });
    views.collect()
}
