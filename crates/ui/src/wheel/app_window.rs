use crate::main_window::MainWindow;
use gpui::*;
use super::control::{Control, native_window};
use super::media_pin::show_pin;
use yncorkit_platform::{memory, overlay};
use yncorkit_platform::journal;

const WINDOW_SIZE: Size<Pixels> = size(px(1344.), px(756.));
const MIN_WINDOW_SIZE: Size<Pixels> = size(px(1120.), px(660.));

pub type Then = Box<dyn FnOnce(&mut MainWindow, &mut Window, &mut Context<MainWindow>)>;

#[derive(Clone, Copy)]
pub struct AppWindow {
    pub window: WindowHandle<MainWindow>,
    native: isize,
}

pub fn update_main(
    cx: &mut App,
    change: impl FnOnce(&mut MainWindow, &mut Context<MainWindow>),
) {
    if let Some(main) = cx.global::<Control>().main {
        let _ = main.window.update(cx, |main, _, cx| change(main, cx));
    }
}

pub fn show_main(then: Option<Then>, cx: &mut App) {
    let Some(main) = cx.global::<Control>().main else {
        return;
    };
    cx.spawn(async move |cx| {
        overlay::reveal(main.native);
        if let Some(then) = then {
            cx.update(|cx| {
                let _ = main.window.update(cx, then);
            });
        }
    })
    .detach();
}

pub fn main_is_seen(cx: &App) -> bool {
    cx.global::<Control>().main.is_some_and(|main| overlay::is_seen(main.native))
}

pub fn hide_main(cx: &mut App) -> bool {
    let control = cx.global::<Control>();
    let Some(main) = control.main.filter(|_| control.has_tray()) else {
        return false;
    };
    cx.spawn(async move |cx| {
        overlay::hide(main.native);
        cx.update(|cx| update_main(cx, MainWindow::pause_film));
        memory::release_unused();
    })
    .detach();
    true
}

pub fn open_main_window(cx: &mut App) {
    let screen = cx.primary_display().map_or(WINDOW_SIZE, |display| display.visible_bounds().size);
    let fit = |wanted: Pixels, least: Pixels, room: Pixels| wanted.min(room).max(least);
    let size = size(
        fit(WINDOW_SIZE.width, MIN_WINDOW_SIZE.width, screen.width),
        fit(WINDOW_SIZE.height, MIN_WINDOW_SIZE.height, screen.height),
    );
    let settings = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size, cx))),
        window_min_size: Some(MIN_WINDOW_SIZE),
        titlebar: Some(TitlebarOptions {
            appears_transparent: true,
            ..TitlebarOptions::default()
        }),
        window_background: if overlay::transparency_enabled() {
            WindowBackgroundAppearance::Blurred
        } else {
            WindowBackgroundAppearance::Opaque
        },
        ..WindowOptions::default()
    };
    let window = cx.open_window(settings, |window, cx| {
        window.on_window_should_close(cx, |_, cx| !hide_main(cx));
        cx.new(|cx| MainWindow::new(window, cx))
    });
    cx.spawn(async move |cx| {
        let window = window.await;
        cx.update(|cx| match window {
            Ok(window) => {
                let native = window.update(cx, |_, window, _| native_window(window));
                let native = native.ok().flatten().unwrap_or_default();
                cx.global_mut::<Control>().main = Some(AppWindow { window, native });
                if let Ok(main) = window.entity(cx) {
                    show_pin(&main, cx);
                }
            }
            Err(error) => {
                journal::note(format_args!("Could not open the window: {error}"));
                cx.quit();
            }
        });
    })
    .detach();
}

pub fn main_window_closed(id: WindowId, cx: &mut App) {
    let main = cx.global::<Control>().main;
    if main.is_some_and(|main| main.window.window_id() == id) {
        cx.quit();
    }
}
