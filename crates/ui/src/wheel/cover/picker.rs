use crate::main_window::MainWindow;
use crate::style::*;
use gpui::*;
use std::time::Duration;
use super::super::colors;
use super::{full_screen, near};
use yncorkit_colors::Color;
use yncorkit_platform::screen::Capture;

const ZOOMS: [i32; 5] = [7, 9, 11, 17, 25];
const LENS: f32 = 154.;
const GOODBYE: Duration = Duration::from_millis(350);

pub struct Picker {
    capture: Capture,
    hint: SharedString,
    copied_text: SharedString,
    main: Entity<MainWindow>,
    at: Option<Point<Pixels>>,
    zoom: usize,
    copied: bool,
    is_done: bool,
    focus: FocusHandle,
}

impl Picker {
    pub fn new(
        capture: Capture,
        [hint, copied_text]: [SharedString; 2],
        main: Entity<MainWindow>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        Self {
            capture,
            hint,
            copied_text,
            main,
            at: None,
            zoom: 2,
            copied: false,
            is_done: false,
            focus,
        }
    }

    fn place(at: Point<Pixels>, window: &Window) -> (i32, i32) {
        let scale = window.scale_factor();
        let pixel = |value: Pixels| (f32::from(value) * scale) as i32;
        (pixel(at.x), pixel(at.y))
    }

    fn move_to(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        if !self.is_done {
            self.copied = false;
            self.at = Some(event.position);
            cx.notify();
        }
    }

    fn choose(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.take(event.position, event.modifiers.shift, window, cx);
    }

    fn take(
        &mut self,
        at: Point<Pixels>,
        stays: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (x, y) = Self::place(at, window);
        let Some(color) = self.color_at(x, y).filter(|_| !self.is_done) else {
            return;
        };
        let tools = self.main.read(cx).settings.tools.clone();
        self.at = Some(at);
        self.copied = true;
        cx.write_to_clipboard(ClipboardItem::new_string(tools.color_format.write(color)));
        cx.notify();
        if stays {
            colors::remember(color, &self.main, cx);
            return;
        }
        self.is_done = true;
        let main = self.main.clone();
        let handle = window.window_handle();
        cx.spawn(async move |_, cx| {
            cx.background_executor().timer(GOODBYE).await;
            cx.update(|cx| {
                let _ = handle.update(cx, |_, window, _| window.remove_window());
                if tools.color_strip || tools.color_panel {
                    colors::show(color, tools.color_panel, &main, cx);
                } else {
                    colors::remember(color, &main, cx);
                }
            });
        })
        .detach();
    }

    fn color_at(&self, x: i32, y: i32) -> Option<Color> {
        self.capture.color_at(x, y).map(|[red, green, blue]| Color::new(red, green, blue))
    }

    fn turn_wheel(&mut self, event: &ScrollEvent, cx: &mut Context<Self>) {
        let way = event.delta.pixel_delta(px(20.)).y;
        self.zoom = if way > px(0.) {
            self.zoom.saturating_sub(1)
        } else {
            (self.zoom + 1).min(ZOOMS.len() - 1)
        };
        cx.notify();
    }

    fn press_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let at = self.at.unwrap_or_else(|| window.mouse_position());
        let step = px(if event.keystroke.modifiers.shift { 10. } else { 1. } / window.scale_factor());
        let way = match event.keystroke.key.as_str() {
            "left" => point(-step, px(0.)),
            "right" => point(step, px(0.)),
            "up" => point(px(0.), -step),
            "down" => point(px(0.), step),
            "enter" | "space" => return self.take(at, event.keystroke.modifiers.shift, window, cx),
            _ => return,
        };
        if !self.is_done {
            self.copied = false;
            self.at = Some(at + way);
            cx.notify();
        }
    }

    fn lens(&self, at: Point<Pixels>, window: &Window) -> Option<Div> {
        let (x, y) = Self::place(at, window);
        let color = self.color_at(x, y)?;
        let count = ZOOMS[self.zoom];
        let (half, side) = (count / 2, LENS / count as f32);
        let cells: Vec<_> = (0..count * count)
            .map(|index| self.color_at(x - half + index % count, y - half + index / count))
            .collect();
        let grid = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let cell = |index: i32| {
                    let (column, row) = (index % count, index / count);
                    let corner = point(px(column as f32 * side), px(row as f32 * side));
                    Bounds::new(bounds.origin + corner, size(px(side), px(side)))
                };
                for (index, color) in cells.iter().enumerate() {
                    let color = color.map_or(surface_color(), Color::number);
                    window.paint_quad(fill(cell(index as i32), rgb(color)));
                }
                let middle = cell(count * count / 2);
                window.paint_quad(outline(middle.dilate(px(1.)), rgb(0x000000), BorderStyle::Solid));
                window.paint_quad(outline(middle, rgb(0xffffff), BorderStyle::Solid));
            },
        );
        let note = if self.copied { self.copied_text.clone() } else { self.hint.clone() };
        let name = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(div().size(px(16.)).rounded(corner_size(4.)).bg(rgb(color.number())))
            .child(title(14., color.hex().into()));
        let lens = near(at, LENS + 22., LENS + 96., window)
            .flex()
            .flex_col()
            .gap(px(5.))
            .w(px(LENS + 22.))
            .p(px(10.))
            .rounded(corner_size(10.))
            .border_1()
            .border_color(line_color())
            .bg(rgb(surface_color()))
            .text_size(font_size(12.))
            .child(grid.size(px(LENS)))
            .child(name)
            .child(color.rgb_text())
            .child(div().text_color(rgb(highlight_color())).child(note));
        Some(lens)
    }
}

impl Render for Picker {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let at = self.at.unwrap_or_else(|| window.mouse_position());
        full_screen(&self.focus)
            .on_mouse_move(cx.listener(|this, event, _, cx| this.move_to(event, cx)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event, window, cx| this.choose(event, window, cx)),
            )
            .on_scroll(cx.listener(|this, event, _, cx| this.turn_wheel(event, cx)))
            .on_key_down(cx.listener(|this, event, window, cx| this.press_key(event, window, cx)))
            .children(self.lens(at, window))
    }
}
