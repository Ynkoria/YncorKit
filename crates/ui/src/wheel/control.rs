use crate::language::Translation;
use crate::main_window::{MainWindow, Page};
use crate::sounds::{Cue, play};
use gpui::*;
use std::time::{Duration, Instant};
use super::app_window::{AppWindow, Then, show_main, update_main};
use super::panel::{EXTRA_WIDTH, HEIGHT};
use super::window::WheelWindow;
use super::{Tool, ToolOptions, WheelSettings, calculator, cover, largest_radius, margin};
use yncorkit_platform::overlay::{Overlay, self};
use yncorkit_platform::screen;
use yncorkit_platform::shortcut::{Listener, ScreenPoint, Shortcut, Signal, TrayTexts, Watched};

const SHORT_PRESS: Duration = Duration::from_millis(250);
const SHORT_WAY: f32 = 24.;
const SMALLEST_RADIUS: f32 = 100.;
const WHEEL_LOOK: Duration = Duration::from_millis(40);
const WHEEL_LOOKS: usize = 40;

type After = Box<dyn FnOnce(&Entity<MainWindow>, &mut App)>;

pub enum Choice {
    Nothing,
    App,
    Tool(Tool),
}

pub struct Control {
    listener: Option<Listener>,
    watched: Watched,
    pub main: Option<AppWindow>,
    wheel: Option<Wheel>,
    settings: WheelSettings,
    labels: Vec<SharedString>,
    opening_wheel: bool,
    open: Option<Open>,
    _signals: Task<()>,
}

struct Wheel {
    window: WindowHandle<WheelWindow>,
    native: isize,
}

struct Open {
    overlay: Overlay,
    pressed: Option<(Instant, ScreenPoint)>,
    has_panel: bool,
}

impl Global for Control {}

pub fn start(cx: &mut App) {
    let (sender, receiver) = async_channel::unbounded();
    let listener = Listener::start(move |signal| {
        let _ = sender.try_send(signal);
    });
    let signals = cx.spawn(async move |cx| {
        while let Ok(signal) = receiver.recv().await {
            handle(signal, cx);
        }
    });
    cx.set_global(Control {
        listener,
        watched: Watched::default(),
        main: None,
        wheel: None,
        settings: WheelSettings::default(),
        labels: Vec::new(),
        opening_wheel: false,
        open: None,
        _signals: signals,
    });
}

pub fn apply(
    settings: &WheelSettings,
    [has_bar, is_safe]: [bool; 2],
    translation: &Translation,
    cx: &mut App,
) {
    if !cx.has_global::<Control>() {
        return;
    }
    let settings = settings.clone();
    let labels = settings
        .slices
        .iter()
        .map(|tool| translation.get(&format!("wheel.tool.{}", tool.name())))
        .collect();
    let control = cx.global_mut::<Control>();
    control.settings = settings.clone();
    control.labels = labels;
    let mod_keys = std::mem::take(&mut control.watched.mod_keys);
    let video_keys = std::mem::take(&mut control.watched.video_keys);
    let clipboard = control.watched.clipboard;
    control.watched = Watched {
        mod_keys,
        video_keys,
        shortcuts: if settings.enabled { settings.shortcuts() } else { Vec::new() },
        tray: settings.tray.then(|| TrayTexts {
            name: translation.get("app.name").to_string(),
            open: translation.get("wheel.tray_open").to_string(),
            quit: translation.get("wheel.tray_quit").to_string(),
            safe_mode: (!is_safe).then(|| translation.get("safe.reopen").to_string()),
            close_bar: has_bar.then(|| translation.get("taskbar.close_all").to_string()),
        }),
        recording: false,
        clipboard,
    };
    control.watch();
    if settings.enabled {
        create_wheel(cx);
    }
    update_look(cx);
}

fn update_look(cx: &mut App) {
    let control = cx.global::<Control>();
    let (settings, labels) = (control.settings.clone(), control.labels.clone());
    if let Some(window) = control.wheel.as_ref().map(|wheel| wheel.window) {
        let _ = window.update(cx, |wheel, _, _| wheel.set_look(settings, labels));
    }
}

pub fn watch_mod_keys(keys: Vec<Shortcut>, cx: &mut App) {
    if cx.has_global::<Control>() {
        let control = cx.global_mut::<Control>();
        if control.watched.mod_keys != keys {
            control.watched.mod_keys = keys;
            control.watch();
        }
    }
}

pub fn watch_video_keys(keys: Vec<Shortcut>, cx: &mut App) {
    if cx.has_global::<Control>() {
        let control = cx.global_mut::<Control>();
        if control.watched.video_keys != keys {
            control.watched.video_keys = keys;
            control.watch();
        }
    }
}

pub fn watch_clipboard(is_on: bool, cx: &mut App) {
    if cx.has_global::<Control>() {
        let control = cx.global_mut::<Control>();
        if control.watched.clipboard != is_on {
            control.watched.clipboard = is_on;
            control.watch();
        }
    }
}

pub fn notify(heading: &str, text: &str, cx: &App) {
    if let Some(listener) = cx.try_global::<Control>().and_then(|control| control.listener.as_ref()) {
        listener.notify(heading, text);
    }
}

pub fn record(recording: bool, cx: &mut App) {
    if cx.has_global::<Control>() {
        let control = cx.global_mut::<Control>();
        control.watched.recording = recording;
        control.watch();
    }
}

impl Control {
    pub fn has_tray(&self) -> bool {
        self.watched.tray.is_some()
    }

    fn tools(&self, cx: &App) -> ToolOptions {
        let main = self.main.map(|main| main.window);
        let tools = main.and_then(|main| main.read_with(cx, |main, _| main.settings.tools.clone()).ok());
        tools.unwrap_or_default()
    }

    fn is_turned_off(&self, tool: Tool, cx: &App) -> bool {
        let main = self.main.map(|main| main.window);
        main.is_some_and(|main| main.read_with(cx, |main, _| main.is_turned_off(tool)).unwrap_or(false))
    }

    fn watch(&self) {
        if let Some(listener) = &self.listener {
            let mut watched = self.watched.clone();
            if watched.recording {
                watched.shortcuts.clear();
                watched.mod_keys.clear();
                watched.video_keys.clear();
            }
            listener.watch(watched);
        }
    }

    fn set_open(&mut self, open: Option<Open>) {
        if let Some(listener) = &self.listener {
            listener.set_wheel_open(open.is_some());
        }
        self.open = open;
    }

    fn radius_at(&self, at: ScreenPoint) -> f32 {
        let radius = self.settings.radius();
        overlay::room(at).map_or(radius, |(width, height)| {
            radius.min(largest_radius(height.min(width - EXTRA_WIDTH) / 2.)).max(SMALLEST_RADIUS)
        })
    }
}

fn window_size(radius: f32) -> (f32, f32) {
    let side = 2. * (radius + margin(radius));
    (side, side.max(HEIGHT))
}

fn create_wheel(cx: &mut App) {
    let control = cx.global_mut::<Control>();
    if control.wheel.is_some() || control.opening_wheel {
        return;
    }
    control.opening_wheel = true;
    let (width, height) = window_size(cx.global::<Control>().settings.radius());
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds(point(px(0.), px(0.)), size(px(width), px(height))))),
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
    let window = cx.open_window(options, |window, cx| cx.new(|cx| WheelWindow::new(window, cx)));
    cx.spawn(async move |cx| {
        let window = window.await.ok();
        cx.update(|cx| {
            let wheel = window.and_then(|window| {
                let native = window.update(cx, |_, window, _| native_window(window)).ok()??;
                overlay::prepare(native);
                Some(Wheel { window, native })
            });
            let control = cx.global_mut::<Control>();
            control.opening_wheel = false;
            control.wheel = wheel;
            update_look(cx);
        });
    })
    .detach();
}

pub fn native_window(window: &Window) -> Option<isize> {
    Some(window.native_handle())
}

fn handle(signal: Signal, cx: &mut AsyncApp) {
    match signal {
        Signal::Pressed(at) => toggle(at, true, cx),
        Signal::KeyPressed(at) => toggle(at, false, cx),
        Signal::OtherKeyPressed(shortcut) => cx.update(|cx| {
            update_main(cx, |main, cx| main.other_key_pressed(shortcut, cx));
        }),
        Signal::Released(at) => cx.update(|cx| release(at, cx)),
        Signal::ClickedElsewhere(at) => cx.update(|cx| {
            let open = cx.global::<Control>().open.as_ref();
            let outside = open.is_some_and(|open| !open.overlay.contains(at));
            if outside {
                close(cx);
            }
        }),
        Signal::Recorded(shortcut) => cx.update(|cx| {
            update_main(cx, |main, cx| main.shortcut_recorded(shortcut, cx));
        }),
        Signal::ShortcutTaken(shortcut) => cx.update(|cx| {
            update_main(cx, |main, cx| main.shortcut_taken(shortcut, cx));
        }),
        Signal::Copied => cx.update(|cx| {
            update_main(cx, |main, cx| main.something_copied(cx));
        }),
        Signal::Show => cx.update(|cx| show_main(None, cx)),
        Signal::Quit => cx.update(|cx| cx.quit()),
        Signal::CloseBar => cx.update(|cx| {
            update_main(cx, |main, cx| main.close_drawn(cx));
        }),
        Signal::ReopenSafely => cx.update(|cx| {
            update_main(cx, |main, cx| main.reopen_safely(cx));
        }),
    }
}

pub fn open_wheel(cx: &mut App) {
    cx.spawn(async move |cx| {
        if wait_for_wheel(cx).await && cx.update(|cx| cx.global::<Control>().open.is_none()) {
            toggle(screen::pointer(), false, cx);
        }
    })
    .detach();
}

async fn wait_for_wheel(cx: &mut AsyncApp) -> bool {
    cx.update(create_wheel);
    for _ in 0..WHEEL_LOOKS {
        if cx.update(|cx| cx.global::<Control>().wheel.is_some()) {
            return true;
        }
        cx.background_executor().timer(WHEEL_LOOK).await;
    }
    false
}

pub fn run_tool(tool: Tool, cx: &mut App) {
    let control = cx.global::<Control>();
    let Some(Ok(main)) = control.main.map(|main| main.window.entity(cx)) else {
        return;
    };
    let tools = control.tools(cx);
    if control.is_turned_off(tool, cx) {
        return show_main(Some(Box::new(|main, _, cx| main.go_to(Page::Tools, cx))), cx);
    }
    let page = tool.page().filter(|_| tool != Tool::Internet);
    match (tool, page) {
        (tool, _) if tool.covers_screen() => cover::open(tool, &main, cx),
        (Tool::Calculator, _) if tools.calculator_full => {
            calculator::open(String::new(), None, screen::pointer(), &main, cx);
        }
        (Tool::Converter, _) => {
            calculator::open(String::new(), Some(tools.converter_start), screen::pointer(), &main, cx);
        }
        (Tool::Warnings, _) => show_main(Some(Box::new(|main, _, cx| main.show_warnings(cx))), cx),
        (_, Some(page)) => show_main(Some(Box::new(move |main, _, cx| main.go_to(page, cx))), cx),
        _ => cx
            .spawn(async move |cx| {
                if !wait_for_wheel(cx).await {
                    return;
                }
                if cx.update(|cx| cx.global::<Control>().open.is_none()) {
                    toggle(screen::pointer(), false, cx);
                }
                cx.update(|cx| open_panel(tool, cx));
            })
            .detach(),
    }
}

fn toggle(at: ScreenPoint, by_mouse: bool, cx: &mut AsyncApp) {
    let target = cx.update(|cx| {
        let control = cx.global::<Control>();
        if control.open.is_some() {
            close(cx);
            return None;
        }
        let wheel = control.wheel.as_ref()?;
        Some((wheel.window, wheel.native, control.radius_at(at)))
    });
    let Some((window, native, radius)) = target else {
        return;
    };
    if overlay::screen_is_taken() {
        return play(Cue::Blocked);
    }
    let (width, height) = window_size(radius);
    let Ok(overlay) = overlay::show(native, at, width, height) else {
        return;
    };
    play(Cue::Open);
    cx.update(|cx| {
        cx.global_mut::<Control>().set_open(Some(Open {
            overlay,
            pressed: by_mouse.then(|| (Instant::now(), at)),
            has_panel: false,
        }));
        let _ = window.update(cx, |wheel, window, cx| wheel.open(radius, window, cx));
    });
}

fn release(at: ScreenPoint, cx: &mut App) {
    let control = cx.global::<Control>();
    let (Some(open), Some(wheel)) = (&control.open, &control.wheel) else {
        return;
    };
    if open.has_panel {
        return;
    }
    let Some((time, start)) = open.pressed else {
        return;
    };
    let scale = open.overlay.scale;
    let (moved_x, moved_y) = distance(start, at, scale);
    if time.elapsed() < SHORT_PRESS && moved_x.hypot(moved_y) < SHORT_WAY {
        return;
    }
    let (x, y) = distance(open.overlay.center, at, scale);
    let window = wheel.window;
    if let Ok(choice) = window.read_with(cx, |wheel, _| wheel.choice_at(x, y)) {
        choose(choice, cx);
    }
}

fn distance(from: ScreenPoint, to: ScreenPoint, scale: f32) -> (f32, f32) {
    ((to.x - from.x) as f32 / scale, (to.y - from.y) as f32 / scale)
}

pub fn choose(choice: Choice, cx: &mut App) {
    cx.defer(move |cx| {
        if cx.global::<Control>().open.is_none() {
            return;
        }
        let tools = cx.global::<Control>().tools(cx);
        if !matches!(choice, Choice::Nothing) {
            play(Cue::Choose);
        }
        match choice {
            Choice::Nothing => close(cx),
            Choice::Tool(tool) if cx.global::<Control>().is_turned_off(tool, cx) => {
                leave_for(Box::new(|main, _, cx| main.go_to(Page::Tools, cx)), cx);
            }
            Choice::Tool(tool) if tool.covers_screen() => open_cover(tool, cx),
            Choice::Tool(Tool::Calculator) if tools.calculator_full => {
                open_calculator(String::new(), None, cx);
            }
            Choice::Tool(Tool::Converter) => {
                open_calculator(String::new(), Some(tools.converter_start.clone()), cx);
            }
            Choice::Tool(tool) if tools.in_app.contains(&tool) => {
                if let Some(page) = tool.page() {
                    leave_for(Box::new(move |main, _, cx| match tool {
                        Tool::Warnings => main.show_warnings(cx),
                        _ => main.go_to(page, cx),
                    }), cx);
                }
            }
            Choice::Tool(tool) => open_panel(tool, cx),
            Choice::App => {
                show_main(None, cx);
                close(cx);
            }
        }
    });
}

pub fn leave_for(then: Then, cx: &mut App) {
    cx.defer(move |cx| {
        show_main(Some(then), cx);
        close(cx);
    });
}

fn open_panel(tool: Tool, cx: &mut App) {
    let control = cx.global_mut::<Control>();
    let (Some(open), Some(wheel), Some(main)) =
        (&mut control.open, &control.wheel, control.main)
    else {
        return;
    };
    let (window, native, overlay) = (wheel.window, wheel.native, open.overlay);
    let is_new = !open.has_panel;
    open.has_panel = true;
    cx.spawn(async move |cx| {
        let wide = if is_new {
            overlay::widen(native, &overlay, EXTRA_WIDTH).ok()
        } else {
            None
        };
        cx.update(|cx| {
            let Ok(main) = main.window.entity(cx) else {
                return;
            };
            if let (Some((overlay, _)), Some(open)) =
                (wide, cx.global_mut::<Control>().open.as_mut())
            {
                open.overlay = overlay;
            }
            let side = wide.map(|(_, side)| side);
            let _ = window.update(cx, |wheel, window, cx| {
                wheel.open_panel(tool, main, side, window, cx);
            });
        });
    })
    .detach();
}

pub fn open_cover(tool: Tool, cx: &mut App) {
    leave_wheel(move |main, cx| cover::open(tool, main, cx), cx);
}

pub fn open_calculator(sum: String, converter: Option<String>, cx: &mut App) {
    let at = screen::pointer();
    leave_wheel(move |main, cx| calculator::open(sum, converter, at, main, cx), cx);
}

fn leave_wheel(after: impl FnOnce(&Entity<MainWindow>, &mut App) + 'static, cx: &mut App) {
    cx.defer(|cx| close_then(Some(Box::new(after)), cx));
}

fn close(cx: &mut App) {
    close_then(None, cx);
}

fn close_then(after: Option<After>, cx: &mut App) {
    let control = cx.global_mut::<Control>();
    control.set_open(None);
    let Some(wheel) = &control.wheel else {
        return;
    };
    let (window, native) = (wheel.window, wheel.native);
    let _ = window.update(cx, |wheel, window, cx| {
        wheel.clear(cx);
        window.on_next_frame(move |_, cx| {
            cx.spawn(async move |cx| {
                if cx.update(|cx| cx.global::<Control>().open.is_some()) {
                    return;
                }
                overlay::hide(native);
                if let Some(after) = after {
                    cx.background_spawn(async { screen::wait_for_redraw() }).await;
                    cx.update(|cx| {
                        let main = cx.global::<Control>().main;
                        if let Some(Ok(main)) = main.map(|main| main.window.entity(cx)) {
                            after(&main, cx);
                        }
                    });
                }
            })
            .detach();
        });
    });
}
