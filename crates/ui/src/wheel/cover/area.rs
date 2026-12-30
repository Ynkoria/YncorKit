use crate::main_window::{MainWindow, Place};
use crate::wheel::show_main;
use gpui::*;
use super::drag::Drag;
use super::shade::{DIM, around};
use super::{full_screen, near, tag, top_hint};
use yncorkit_video::Area;

const SMALLEST: u32 = 64;

pub struct AreaCover {
    hint: SharedString,
    corner: (i32, i32),
    main: Entity<MainWindow>,
    drag: Option<Drag>,
    focus: FocusHandle,
    returns: bool,
}

impl AreaCover {
    pub fn new(
        hint: SharedString,
        corner: (i32, i32),
        main: Entity<MainWindow>,
        returns: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        cx.on_release(|this, cx| {
            if this.returns {
                cx.defer(|cx| show_main(None, cx));
            }
        })
        .detach();
        Self { hint, corner, main, drag: None, focus, returns }
    }

    fn stop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(drag) = self.drag.take() else {
            return;
        };
        let [left, top, width, height] = drag.screen_area(window.scale_factor());
        if width >= SMALLEST && height >= SMALLEST {
            let (left, top) = (self.corner.0 + left as i32, self.corner.1 + top as i32);
            self.start(Some(Area { left, top, width, height }), window, cx);
        }
        cx.notify();
    }

    fn start(&mut self, area: Option<Area>, window: &mut Window, cx: &mut Context<Self>) {
        self.returns = false;
        window.remove_window();
        let main = self.main.clone();
        cx.defer(move |cx| main.update(cx, |main, cx| main.start_video(area.map_or(Place::Screen, Place::Area), cx)));
    }
}

impl Render for AreaCover {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let area = full_screen(&self.focus)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.drag = Some(Drag::new(event.position));
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                if let Some(drag) = &mut this.drag {
                    drag.follow(event.position, false);
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| this.stop(window, cx)),
            )
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "enter" {
                    this.start(None, window, cx);
                }
            }));
        let Some(drag) = self.drag else {
            let dim = div().absolute().inset_0().bg(rgba(DIM));
            return area.child(dim).child(top_hint(self.hint.clone()));
        };
        let [_, _, width, height] = drag.screen_area(window.scale_factor());
        area.child(around(drag.area()))
            .child(near(drag.end, 230., 34., window).child(tag(format!("{width} × {height}").into())))
    }
}
