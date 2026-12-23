use crate::main_window::MainWindow;
use gpui::*;
use std::time::Duration;
use super::drag::Drag;
use super::shade::{DIM, around};
use super::super::control::native_window;
use super::{full_screen, near, tag, top_hint};
use yncorkit_notebook::{encode, save_screenshot};
use yncorkit_platform::clipboard;
use yncorkit_platform::screen::Capture;

const SMALLEST: u32 = 4;
const GOODBYE: Duration = Duration::from_millis(900);

pub struct ScreenshotCover {
    capture: Option<Capture>,
    texts: [SharedString; 3],
    main: Entity<MainWindow>,
    drag: Option<Drag>,
    message: Option<SharedString>,
    focus: FocusHandle,
}

impl ScreenshotCover {
    pub fn new(
        capture: Capture,
        texts: [SharedString; 3],
        main: Entity<MainWindow>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        Self {
            capture: Some(capture),
            texts,
            main,
            drag: None,
            message: None,
            focus,
        }
    }

    fn follow(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        if let Some(drag) = self.drag.as_mut().filter(|drag| drag.is_active) {
            drag.follow(event.position, false);
            cx.notify();
        }
    }

    fn stop(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(drag) = self.drag.as_mut().filter(|drag| drag.is_active) else {
            return;
        };
        drag.is_active = false;
        let area = drag.screen_area(window.scale_factor());
        if area[2] < SMALLEST || area[3] < SMALLEST {
            self.drag = None;
        } else {
            self.take(area, window, cx);
        }
        cx.notify();
    }

    fn take_all(&mut self, window: &Window, cx: &mut Context<Self>) {
        let size = self.capture.as_ref().map(|capture| [0, 0, capture.width, capture.height]);
        if let Some(area) = size {
            self.take(area, window, cx);
        }
    }

    fn take(&mut self, area: [u32; 4], window: &Window, cx: &mut Context<Self>) {
        let [left, top, width, height] = area;
        let part = self.capture.take().and_then(|capture| capture.part(left, top, width, height));
        let (Some(part), Some(native)) = (part, native_window(window)) else {
            return;
        };
        let tools = &self.main.read(cx).settings.tools;
        let (saves, copies) = (tools.screenshot_saves, tools.screenshot_copies);
        let job = cx.background_spawn(async move {
            let png = encode(&part)?;
            let saved = if saves { save_screenshot(&png).map(drop) } else { Ok(()) };
            Ok::<_, std::io::Error>((part, png, saved))
        });
        let handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            let done = job.await.is_ok_and(|(part, png, saved)| {
                let copied = !copies || clipboard::copy_image(native, &part, &png).is_ok();
                copied && saved.is_ok()
            });
            let _ = this.update(cx, |this, cx| {
                this.message = Some(this.texts[if done { 1 } else { 2 }].clone());
                this.main.update(cx, |main, cx| main.refresh_notes(cx));
                cx.notify();
            });
            cx.background_executor().timer(GOODBYE).await;
            let _ = handle.update(cx, |_, window, _| window.remove_window());
        })
        .detach();
    }
}

impl Render for ScreenshotCover {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let area = full_screen(&self.focus)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    if this.capture.is_some() {
                        this.drag = Some(Drag::new(event.position));
                        cx.notify();
                    }
                }),
            )
            .on_mouse_move(cx.listener(|this, event, _, cx| this.follow(event, cx)))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| this.stop(window, cx)),
            )
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "enter" {
                    this.take_all(window, cx);
                }
            }));
        let Some(drag) = self.drag else {
            let text = self.message.clone().unwrap_or_else(|| self.texts[0].clone());
            return area.child(div().absolute().inset_0().bg(rgba(DIM))).child(top_hint(text));
        };
        let [_, _, width, height] = drag.screen_area(window.scale_factor());
        let text = self.message.clone();
        let text = text.unwrap_or_else(|| format!("{width} × {height}").into());
        area.child(around(drag.area()))
            .child(near(drag.end, 230., 34., window).child(tag(text)))
    }
}
