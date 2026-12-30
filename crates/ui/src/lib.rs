mod color_chooser;
mod feature;
mod language;
mod latest;
mod licenses;
mod main_window;
mod module;
mod pages;
mod safety;
mod settings;
mod sounds;
mod style;
mod taskbar;
mod text_box;
mod wheel;

use safety::guard;
use yncorkit_platform::{journal, shortcut};

pub fn run() {
    let mut arguments = std::env::args().skip(1);
    let first = arguments.next();
    match first.as_deref() {
        Some(taskbar::ARGUMENT) if taskbar::IS_OFFERED => return taskbar::run(),
        Some(taskbar::ARGUMENT) => return,
        Some(guard::ARGUMENT) => return guard::run(arguments.next()),
        _ => {}
    }
    let is_again = first.as_deref() == Some(guard::AGAIN);
    if first.as_deref() == Some(guard::SAFE) || (!is_again && shortcut::is_shift_down()) {
        safety::ask_for_safe_mode();
    }
    if shortcut::show_running() {
        return;
    }
    journal::watch_crashes();
    guard::start();
    let app = gpui_platform::application();
    app.run(move |cx| {
        text_box::bind_keys(cx);
        main_window::bind_keys(cx);
        wheel::start(cx);
        wheel::open_main_window(cx);
        cx.on_window_closed(|cx, id| wheel::main_window_closed(id, cx)).detach();
        if !is_again {
            cx.activate(true);
        }
    });
}
