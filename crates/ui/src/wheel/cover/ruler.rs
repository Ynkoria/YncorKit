use crate::style::*;
use gpui::*;
use super::drag::Drag;
use super::{full_screen, near, tag, top_hint};

pub struct Ruler {
    hint: SharedString,
    is_straight: bool,
    drag: Option<Drag>,
    focus: FocusHandle,
}

impl Ruler {
    pub fn new(
        hint: SharedString,
        is_straight: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        Self {
            hint,
            is_straight,
            drag: None,
            focus,
        }
    }

    fn follow(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        if let Some(drag) = self.drag.as_mut().filter(|drag| drag.is_active) {
            drag.follow(event.position, event.modifiers.shift != self.is_straight);
            cx.notify();
        }
    }

    fn stop(&mut self, cx: &mut Context<Self>) {
        if let Some(drag) = &mut self.drag {
            drag.is_active = false;
            if drag.start == drag.end {
                self.drag = None;
            }
            cx.notify();
        }
    }
}

impl Render for Ruler {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let area = full_screen(&self.focus)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.drag = Some(Drag::new(event.position));
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, event, _, cx| this.follow(event, cx)))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| this.stop(cx)));
        let Some(drag) = self.drag else {
            return area.child(top_hint(self.hint.clone()));
        };
        let [_, _, width, height] = drag.screen_area(window.scale_factor());
        let length = (width as f32).hypot(height as f32).round();
        let text = if width == 0 || height == 0 {
            format!("{length} px")
        } else {
            format!("{width} × {height} px  •  {length} px")
        };
        area.child(measure(drag))
            .child(near(drag.end, 230., 34., window).child(tag(text.into())))
    }
}

fn measure(drag: Drag) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let origin = bounds.origin;
            let mut frame = drag.area();
            frame.origin += origin;
            window.paint_quad(outline(frame, faded(highlight_color(), 0x90), BorderStyle::Solid));
            for (width, color) in [(4., rgba(0x000000a0)), (2., rgb(accent_color()))] {
                let mut line = PathBuilder::stroke(px(width));
                line.move_to(origin + drag.start);
                line.line_to(origin + drag.end);
                if let Ok(line) = line.build() {
                    window.paint_path(line, color);
                }
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}
