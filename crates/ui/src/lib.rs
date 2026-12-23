mod color_chooser;
mod language;
mod licenses;
mod main_window;
mod pages;
mod settings;
mod style;
mod text_box;
mod wheel;

use yncorkit_platform::shortcut;

pub fn run() {
    if shortcut::show_running() {
        return;
    }
    let app = gpui_platform::application();
    app.run(|cx| {
        text_box::bind_keys(cx);
        main_window::bind_keys(cx);
        wheel::start(cx);
        wheel::open_main_window(cx);
        cx.on_window_closed(|cx, id| wheel::main_window_closed(id, cx)).detach();
        cx.activate(true);
    });
}
