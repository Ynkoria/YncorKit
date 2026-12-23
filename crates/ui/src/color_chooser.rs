use crate::style::*;
use gpui::*;
use std::cell::Cell;
use std::rc::Rc;
use yncorkit_colors::{Color, Hsv};

const HUES: [u32; 7] = [0xff0000, 0xffff00, 0x00ff00, 0x00ffff, 0x0000ff, 0xff00ff, 0xff0000];

pub struct Chosen(pub Color);

pub struct ColorChooser {
    hsv: Hsv,
    square_height: f32,
    hue_height: f32,
    square: Rc<Cell<Bounds<Pixels>>>,
    hue: Rc<Cell<Bounds<Pixels>>>,
    dragged: Option<Part>,
}

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Square,
    Hue,
}

impl EventEmitter<Chosen> for ColorChooser {}

impl ColorChooser {
    pub fn new(color: Color, square_height: f32, hue_height: f32) -> Self {
        Self {
            hsv: color.hsv(),
            square_height,
            hue_height,
            square: Rc::default(),
            hue: Rc::default(),
            dragged: None,
        }
    }

    pub fn color(&self) -> Color {
        self.hsv.into()
    }

    pub fn show(&mut self, color: Color, cx: &mut Context<Self>) {
        if self.color() != color {
            self.hsv = color.hsv();
            cx.notify();
        }
    }

    fn start(
        &self,
        part: Part,
        cx: &mut Context<Self>,
    ) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
        cx.listener(move |this, event: &MouseDownEvent, _, cx| {
            this.dragged = Some(part);
            this.drag(part, event.position, cx);
        })
    }

    fn drag(&mut self, part: Part, at: Point<Pixels>, cx: &mut Context<Self>) {
        let area = if part == Part::Square { &self.square } else { &self.hue }.get();
        let away = at - area.origin;
        let x = (away.x / area.size.width).clamp(0., 1.);
        let y = (away.y / area.size.height).clamp(0., 1.);
        match part {
            Part::Square => {
                self.hsv.saturation = x;
                self.hsv.value = 1. - y;
            }
            Part::Hue => self.hsv.hue = x * 359.9,
        }
        cx.emit(Chosen(self.color()));
        cx.notify();
    }
}

impl Render for ColorChooser {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pure = Color::from(Hsv { hue: self.hsv.hue, saturation: 1., value: 1. }).number();
        let layer = || div().absolute().inset_0().rounded(corner_size(self.square_height / 24. + 2.));
        let handle_size = if self.square_height > 100. { 16. } else { 9. };
        let square = div()
            .id("square")
            .relative()
            .h(px(self.square_height))
            .cursor(CursorStyle::Crosshair)
            .child(layer().bg(blend(90., rgb(0xffffff), rgb(pure))))
            .child(layer().bg(blend(180., rgba(0x00000000), rgb(0x000000))))
            .child(measured(&self.square))
            .child(
                handle(handle_size)
                    .left(relative(self.hsv.saturation))
                    .top(relative(1. - self.hsv.value))
                    .bg(rgb(self.color().number())),
            )
            .on_mouse_down(MouseButton::Left, self.start(Part::Square, cx));
        let parts = HUES.windows(2).enumerate().map(|(index, pair)| {
            let part = div().flex_1().h_full().bg(blend(90., rgb(pair[0]), rgb(pair[1])));
            match index {
                0 => part.rounded_l_full(),
                5 => part.rounded_r_full(),
                _ => part,
            }
        });
        let hue_handle = handle(handle_size.min(self.hue_height + 2.));
        let hue = div()
            .id("hue")
            .relative()
            .flex()
            .h(px(self.hue_height))
            .cursor_pointer()
            .children(parts)
            .child(measured(&self.hue))
            .child(hue_handle.left(relative(self.hsv.hue / 360.)).top(relative(0.5)).bg(rgb(pure)))
            .on_mouse_down(MouseButton::Left, self.start(Part::Hue, cx));
        div()
            .flex()
            .flex_col()
            .gap(px(self.square_height / 24. + 4.))
            .child(square)
            .child(hue)
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                match this.dragged {
                    Some(part) if event.pressed_button == Some(MouseButton::Left) => {
                        this.drag(part, event.position, cx);
                    }
                    _ => this.dragged = None,
                }
            }))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, _| this.dragged = None))
    }
}

fn measured(place: &Rc<Cell<Bounds<Pixels>>>) -> impl IntoElement {
    let place = place.clone();
    canvas(move |bounds, _, _| place.set(bounds), |_, (), _, _| ()).absolute().inset_0().size_full()
}

fn handle(size: f32) -> Div {
    div()
        .absolute()
        .ml(px(-size / 2.))
        .mt(px(-size / 2.))
        .size(px(size))
        .rounded_full()
        .border(px(if size > 12. { 2. } else { 1.4 }))
        .border_color(rgb(0xffffff))
}
