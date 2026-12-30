use crate::main_window::MainWindow;
use crate::style::*;
use crate::wheel::Target;
use gpui::prelude::*;
use gpui::*;
use yncorkit_platform::windows_list::OpenWindow;

impl MainWindow {
    pub fn window_choice(&self, cx: &mut Context<Self>) -> Option<Div> {
        let options = &self.settings.tools.video;
        if options.target != Target::Window {
            return None;
        }
        let is_open = self.preview.are_windows_open;
        let opener = button("choose_window", ButtonKind::Plain, None, self.chosen_window_name())
            .w_full()
            .min_w_0()
            .justify_between()
            .child(icon!("down").size(px(14.)).flex_shrink_0().text_color(rgb(muted_color())))
            .when(!is_open, |opener| {
                opener.on_click(cx.listener(|this, _, _, cx| this.show_windows(cx)))
            });
        let list = is_open.then(|| deferred(arrive("list", DROP, self.window_list(cx))).with_priority(1));
        let note = options.window_app.is_some().then(|| muted(12.).child(self.text("video.window_note")));
        Some(
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(div().relative().child(opener).children(list))
                .children(note),
        )
    }

    fn chosen_window_name(&self) -> SharedString {
        let Some(app) = &self.settings.tools.video.window_app else {
            return self.text("video.front_window");
        };
        if self.streaming() {
            return self.text("privacy.hidden_while_streaming");
        }
        match &self.filming.window {
            Some(window) => written(window),
            None => app.clone().into(),
        }
    }

    fn window_list(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let chosen = self.filming.window.as_ref().map(|window| window.handle);
        let is_front = self.settings.tools.video.window_app.is_none();
        let front = menu_row("front_window", self.text("video.front_window"), is_front)
            .on_click(cx.listener(|this, _, _, cx| this.choose_window(None, cx)));
        let open = self.preview.windows.iter().filter(|_| !self.streaming());
        let rows: Vec<_> = open
            .enumerate()
            .map(|(index, window)| {
                let is_chosen = !is_front && chosen == Some(window.handle);
                let window = window.clone();
                menu_row(("window", index), written(&window), is_chosen).on_click(cx.listener(
                    move |this, _, _, cx| this.choose_window(Some(window.clone()), cx),
                ))
            })
            .collect();
        let list = menu_list("windows").top(px(36.)).left_0().right_0().child(front).children(rows);
        list.on_mouse_down_out(cx.listener(|this, _, _, cx| {
            this.preview.are_windows_open = false;
            cx.notify();
        }))
    }
}

fn written(window: &OpenWindow) -> SharedString {
    format!("{} • {}", window.app.name, window.title).into()
}
