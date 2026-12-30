use crate::main_window::{Editor, MENU_WIDTH, MainWindow, crop_between, frame_text};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::side::SIDE;
use yncorkit_editor::Crop;

const SIDES: f32 = 72.;
const REST: f32 = 440.;
const HEIGHTS: (f32, f32) = (270., 700.);
const PADDING: f32 = 12.;
const TRANSPORT: f32 = 44.;
const FULL: Crop = Crop { left: 0., top: 0., right: 1., bottom: 1. };

pub struct Room {
    pub whole: f32,
    width: f32,
    height: f32,
}

pub fn room(window: &Window) -> Room {
    let size = window.viewport_size();
    let whole = (f32::from(size.height) - REST).clamp(HEIGHTS.0, HEIGHTS.1);
    let width = f32::from(size.width) - MENU_WIDTH - SIDES - SIDE - 2. * PADDING;
    Room { whole, width, height: whole - TRANSPORT - 2. * PADDING }
}

impl MainWindow {
    pub fn editor_stage(
        &self,
        editor: &Editor,
        room: &Room,
        cx: &mut Context<Self>,
    ) -> Div {
        let hint = if editor.is_cropping { Some("editor.crop_hint") } else { editor.message };
        let hint = hint.map(|name| {
            let text = div()
                .px(px(12.))
                .py(px(5.))
                .rounded(corner_size(7.))
                .bg(faded(surface_color(), 0xe8))
                .text_size(font_size(12.5))
                .child(self.text(name));
            div().absolute().top(px(10.)).left_0().right_0().flex().justify_center().child(text)
        });
        panel()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .p(px(PADDING))
            .border_color(faded(highlight_color(), 0x90))
            .child(self.film_picture(editor, room, cx).relative().children(hint))
            .child(self.editor_transport(editor, cx))
    }

    fn film_picture(&self, editor: &Editor, room: &Room, cx: &mut Context<Self>) -> Div {
        let stage = div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .h(px(room.height))
            .rounded(corner_size(10.))
            .bg(rgb(0x000000));
        let Some(picture) = &editor.picture else {
            return stage;
        };
        let size = picture.size(0);
        let crop = editor.film.crop.filter(|_| !editor.is_cropping).unwrap_or(FULL);
        let (across, down) = (crop.right - crop.left, crop.bottom - crop.top);
        let (wide, tall) = (size.width.0 as f32 * across, size.height.0 as f32 * down);
        let scale = (room.width / wide).min(room.height / tall);
        let (width, height) = (wide * scale, tall * scale);
        let image = img(picture.clone())
            .absolute()
            .left(px(-crop.left / across * width))
            .top(px(-crop.top / down * height))
            .w(px(width / across))
            .h(px(height / down));
        let frame = div()
            .id("editor_stage")
            .relative()
            .overflow_hidden()
            .w(px(width))
            .h(px(height))
            .child(image);
        stage.child(if editor.is_cropping {
            self.crop_layer(editor, frame, cx)
        } else {
            frame.on_click(cx.listener(|this, _, _, cx| this.toggle_film(cx)))
        })
    }

    fn crop_layer(
        &self,
        editor: &Editor,
        frame: Stateful<Div>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let place = editor.stage.clone();
        let chosen = editor.dragged.map(|(first, last)| crop_between(first, last)).or(editor.film.crop);
        frame
            .cursor_crosshair()
            .child(
                canvas(move |bounds, _, _| place.set(bounds), |_, (), _, _| ())
                    .absolute()
                    .size_full(),
            )
            .children(chosen.map(|crop| {
                div()
                    .absolute()
                    .left(relative(crop.left))
                    .top(relative(crop.top))
                    .w(relative(crop.right - crop.left))
                    .h(relative(crop.bottom - crop.top))
                    .border_2()
                    .border_color(rgb(highlight_color()))
                    .bg(faded(highlight_color(), 0x30))
            }))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, event: &MouseDownEvent, _, cx| {
                if let Some(editor) = &mut this.editor {
                    let at = inside(editor.stage.get(), event.position);
                    editor.dragged = Some((at, at));
                    cx.notify();
                }
            }))
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                if let Some(editor) = &mut this.editor
                    && let Some((_, last)) = &mut editor.dragged
                {
                    *last = inside(editor.stage.get(), event.position);
                    cx.notify();
                }
            }))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| this.end_crop(cx)))
            .on_mouse_up_out(MouseButton::Left, cx.listener(|this, _, _, cx| this.end_crop(cx)))
    }

    fn editor_transport(&self, editor: &Editor, cx: &mut Context<Self>) -> Div {
        let (icon, name) = if editor.is_playing {
            (icon!("pause"), "media.pause")
        } else {
            (icon!("play"), "media.play")
        };
        let play = button("editor_play", ButtonKind::Primary, Some(icon), SharedString::default())
            .aria_label(self.text(name))
            .gap_0()
            .w(px(54.))
            .on_click(cx.listener(|this, _, _, cx| this.toggle_film(cx)));
        let repeat = self
            .editor_button("editor.loop", icon!("repeat"), true, Self::toggle_loop, cx)
            .when(editor.is_looping, |button| button.border_color(rgb(highlight_color())));
        let buttons = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(self.editor_button("editor.to_start", icon!("previous"), true, |this, cx| this.move_film(0, cx), cx))
            .child(self.editor_button("editor.step_back", icon!("step-back"), true, |this, cx| this.step_film(false, cx), cx))
            .child(play)
            .child(self.editor_button("editor.step_forward", icon!("step-forward"), true, |this, cx| this.step_film(true, cx), cx))
            .child(self.editor_button("editor.to_end", icon!("next"), true, |this, cx| this.move_film(u64::MAX, cx), cx))
            .child(repeat);
        let film = &editor.film;
        let [time, length] = [editor.frame, film.length()].map(|frame| frame_text(frame, film.rate));
        let details = &editor.details;
        let shape = format!("{} × {}", details.width, details.height);
        div()
            .flex()
            .flex_shrink_0()
            .items_end()
            .justify_between()
            .h(px(TRANSPORT))
            .child(title(13., format!("{time} / {length}").into()).w(px(160.)).pb(px(7.)))
            .child(buttons)
            .child(muted(12.5).w(px(160.)).pb(px(7.)).text_right().child(shape))
    }
}

fn inside(bounds: Bounds<Pixels>, at: Point<Pixels>) -> Point<f32> {
    let part = |at: Pixels, start: Pixels, side: Pixels| {
        ((at - start) / side.max(px(1.))).clamp(0., 1.)
    };
    point(
        part(at.x, bounds.origin.x, bounds.size.width),
        part(at.y, bounds.origin.y, bounds.size.height),
    )
}
