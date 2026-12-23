use crate::licenses;
use crate::main_window::MainWindow;
use crate::style::*;
use gpui::prelude::*;
use gpui::*;

const ABOUT: &str = concat!(
    "YncorKit ",
    env!("CARGO_PKG_VERSION"),
    " • © 2026 ",
    env!("CARGO_PKG_AUTHORS")
);

impl MainWindow {
    pub fn about(&self) -> Div {
        let components = link("components", self.text("settings.components"));
        panel()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_between()
            .p(px(18.))
            .child(title(14.5, ABOUT.into()))
            .child(components.on_click(|_, _, cx| licenses::open(cx)))
    }
}
