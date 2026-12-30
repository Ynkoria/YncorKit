mod area;
pub mod drag;
mod picker;
pub mod ruler;
mod screenshot;
pub mod shade;

use crate::main_window::MainWindow;
use crate::style::*;
use gpui::*;
use area::AreaCover;
use picker::Picker;
use ruler::{Ruler, RulerScreen};
use screenshot::ScreenshotCover;
use super::Tool;
use super::control::native_window;
use yncorkit_platform::shortcut::ScreenPoint;
use yncorkit_platform::{overlay, screen};

const CATCH_CLICKS: u32 = 0x00000001;

pub fn open(tool: Tool, main: &Entity<MainWindow>, cx: &mut App) {
    let at = screen::pointer();
    let text = |name: &str| main.read(cx).text(name);
    match tool {
        Tool::ColorPicker => {
            let texts = [text("wheel.picker_hint"), text("wheel.copied")];
            let main = main.clone();
            if let Some(capture) = capture(at, &main, cx) {
                open_window(at, cx, |window, cx| Picker::new(capture, texts, main, window, cx));
            }
        }
        Tool::Screenshot => {
            let names = ["screenshot_hint", "screenshot_saved", "screenshot_failed"];
            let texts = names.map(|name| text(&format!("wheel.{name}")));
            let main = main.clone();
            if let Some(capture) = capture(at, &main, cx) {
                open_window(at, cx, |window, cx| {
                    ScreenshotCover::new(capture, texts, main, window, cx)
                });
            }
        }
        Tool::VideoRecorder => {
            open_area(main, false, cx);
        }
        Tool::Ruler => {
            let main = main.clone();
            let screen = RulerScreen {
                capture: screen::capture(at).ok(),
                corner: screen::monitor(at).map_or([0, 0], |[left, top, ..]| [left, top]),
                dots_per_inch: screen::dots_per_inch(at),
            };
            open_window(at, cx, move |window, cx| Ruler::new(screen, main, window, cx));
        }
        _ => {}
    }
}

pub fn open_area(main: &Entity<MainWindow>, returns: bool, cx: &mut App) {
    let at = screen::pointer();
    let (hint, main) = (main.read(cx).text("video.area_hint"), main.clone());
    let corner = screen::monitor(at).map_or((0, 0), |[left, top, ..]| (left, top));
    open_window(at, cx, move |window, cx| {
        AreaCover::new(hint, corner, main, returns, window, cx)
    });
}

fn capture(at: ScreenPoint, main: &Entity<MainWindow>, cx: &mut App) -> Option<screen::Capture> {
    let capture = screen::capture(at).ok();
    if capture.is_none() {
        main.update(cx, |main, cx| main.show_problem("problem.no_capture", cx));
    }
    capture
}

pub fn open_window<V: Render>(
    at: ScreenPoint,
    cx: &mut App,
    build: impl FnOnce(&mut Window, &mut Context<V>) -> V + 'static,
) {
    open_popup(cx, move |native| overlay::cover(native, at), build);
}

pub fn open_popup<V: Render>(
    cx: &mut App,
    place: impl FnOnce(isize) -> yncorkit_platform::Result<()> + 'static,
    build: impl FnOnce(&mut Window, &mut Context<V>) -> V + 'static,
) {
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds(
            point(px(0.), px(0.)),
            size(px(300.), px(300.)),
        ))),
        titlebar: None,
        focus: false,
        show: false,
        kind: WindowKind::PopUp,
        is_movable: false,
        is_resizable: false,
        is_minimizable: false,
        window_background: WindowBackgroundAppearance::Transparent,
        ..WindowOptions::default()
    };
    let window = cx.open_window(options, |window, cx| cx.new(|cx| build(window, cx)));
    cx.spawn(async move |cx| {
        let Ok(window) = window.await else {
            return;
        };
        let native = cx.update(|cx| {
            window.update(cx, |_, window, _| native_window(window)).ok().flatten()
        });
        let shown = native.is_some_and(|native| {
            overlay::prepare(native);
            place(native).is_ok()
        });
        if !shown {
            cx.update(|cx| {
                let _ = window.update(cx, |_, window, _| window.remove_window());
            });
        }
    })
    .detach();
}

fn full_screen(focus: &FocusHandle) -> Div {
    div()
        .size_full()
        .relative()
        .track_focus(focus)
        .bg(rgba(CATCH_CLICKS))
        .cursor(CursorStyle::Crosshair)
        .font(app_font())
        .text_color(rgb(text_color()))
        .on_mouse_down(MouseButton::Right, |_, window, _| window.remove_window())
        .on_key_down(|event, window, _| {
            if event.keystroke.key == "escape" {
                window.remove_window();
            }
        })
}

fn tag(text: SharedString) -> Div {
    div()
        .px(px(12.))
        .py(px(6.))
        .rounded(corner_size(8.))
        .border_1()
        .border_color(line_color())
        .bg(faded(surface_color(), 0xf4))
        .text_size(font_size(13.))
        .font_weight(FontWeight::MEDIUM)
        .child(text)
}

fn top_hint(text: SharedString) -> Div {
    div()
        .absolute()
        .top(px(24.))
        .left_0()
        .right_0()
        .flex()
        .justify_center()
        .child(tag(text))
}

fn near(at: Point<Pixels>, width: f32, height: f32, window: &Window) -> Div {
    const AWAY: Pixels = px(18.);
    let (area, box_size) = (window.viewport_size(), size(px(width), px(height)));
    let left = if at.x + AWAY + box_size.width > area.width {
        at.x - AWAY - box_size.width
    } else {
        at.x + AWAY
    };
    let top = if at.y + AWAY + box_size.height > area.height {
        at.y - AWAY - box_size.height
    } else {
        at.y + AWAY
    };
    div().absolute().left(left.max(px(0.))).top(top.max(px(0.)))
}
