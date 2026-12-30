use crate::main_window::MainWindow;
use crate::style::*;
use crate::wheel::VideoOptions;
use gpui::prelude::*;
use gpui::*;
use super::tabs::tab;

pub const STEPS: usize = 21;
pub const STEP: usize = 5;

struct Line {
    name: &'static str,
    icon: Svg,
    is_on: bool,
    volume: u32,
    switch: fn(&mut VideoOptions) -> &mut bool,
    change: fn(&mut VideoOptions) -> &mut u32,
}

impl MainWindow {
    pub fn sound_lines(&self, cx: &mut Context<Self>) -> Div {
        let used = &self.settings.tools.video;
        let computer = Line {
            name: "video.sound",
            icon: icon!("sound"),
            is_on: used.sound,
            volume: used.computer_volume,
            switch: |options| &mut options.sound,
            change: |options| &mut options.computer_volume,
        };
        let microphone = Line {
            name: "video.microphone",
            icon: icon!("microphone"),
            is_on: used.microphone,
            volume: used.microphone_volume,
            switch: |options| &mut options.microphone,
            change: |options| &mut options.microphone_volume,
        };
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(self.sound_line(computer, cx))
            .child(self.sound_line(microphone, cx))
    }

    pub fn recorder_sound_tab(&self, cx: &mut Context<Self>) -> Div {
        let used = &self.settings.tools.video;
        let modes = used.sound.then(|| self.sound_modes(cx));
        let details = match (used.sound, used.mixer, used.only_app) {
            (true, true, _) => Some(self.app_mixer(cx)),
            (true, false, true) => Some(muted(12.).child(self.text("video.only_app_note"))),
            _ => None,
        };
        let is_mixed = used.sound && used.mixer;
        let note = (!is_mixed).then(|| muted(12.).child(self.text("video.folder_note")));
        let choice = used.microphone.then(|| self.microphone_choice(cx));
        tab()
            .children(modes)
            .children(details)
            .children(choice.map(|choice| self.video_row("video.microphone", choice)))
            .children(note)
    }

    fn sound_line(&self, line: Line, cx: &mut Context<Self>) -> Div {
        let Line { name, icon, is_on, volume, switch: value, change } = line;
        let text = self.text(name);
        let main = cx.entity();
        let set = move |step: &usize, _: &mut Window, cx: &mut App| {
            let volume = (step * STEP) as u32;
            main.update(cx, |this, cx| {
                this.change_tools(|tools| *change(&mut tools.video) = volume, cx);
            });
        };
        let step = (volume as usize / STEP).min(STEPS - 1);
        let bar = slider((name, 1usize), text.clone(), STEPS, step, highlight_color(), set);
        let switch = switch(name, is_on, text.clone()).on_click(cx.listener(move |this, _, _, cx| {
            this.change_tools(|tools| *value(&mut tools.video) ^= true, cx);
        }));
        let color = if is_on { highlight_color() } else { muted_color() };
        let sign = icon.size(px(17.)).flex_shrink_0().text_color(rgb(color));
        let level = is_on.then(|| self.counted_text("system.percent", volume as usize));
        level_row(sign, text, level, bar, switch)
    }

    fn microphone_choice(&self, cx: &mut Context<Self>) -> Div {
        let chosen = self.settings.tools.video.microphone_device.as_ref();
        let known = &self.preview.microphones;
        let name = known.iter().find(|known| Some(&known.id) == chosen);
        let name = name.map(|known| known.name.clone().into());
        let name = name.unwrap_or_else(|| self.text("video.default_microphone"));
        let is_open = self.preview.is_list_open;
        let opener = button("choose_microphone", ButtonKind::Plain, None, name.clone())
            .w_full()
            .min_w_0()
            .justify_between()
            .child(icon!("down").size(px(14.)).flex_shrink_0().text_color(rgb(muted_color())))
            .when(!is_open, |opener| {
                opener.on_click(cx.listener(|this, _, _, cx| {
                    this.preview.is_list_open = true;
                    this.read_microphones(cx);
                    cx.notify();
                }))
            });
        let list = is_open.then(|| deferred(arrive("list", DROP, self.microphone_list(cx))).with_priority(1));
        div().relative().child(opener).children(list)
    }

    fn microphone_list(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let chosen = &self.settings.tools.video.microphone_device;
        let first = (None, self.text("video.default_microphone"));
        let known = self.preview.microphones.iter();
        let known = known.map(|known| (Some(known.id.clone()), known.name.clone().into()));
        let rows: Vec<_> = std::iter::once(first).chain(known).enumerate().map(|(index, (id, name))| {
            menu_row(("microphone", index), name, *chosen == id).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.preview.is_list_open = false;
                    this.change_tools(|tools| tools.video.microphone_device = id.clone(), cx);
                },
            ))
        }).collect();
        menu_list("microphones").top(px(36.)).left_0().right_0().children(rows).on_mouse_down_out(
            cx.listener(|this, _, _, cx| {
                this.preview.is_list_open = false;
                cx.notify();
            }),
        )
    }
}

pub fn level_row(
    sign: impl IntoElement,
    text: SharedString,
    level: Option<SharedString>,
    bar: Stateful<Div>,
    switch: Stateful<Div>,
) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .min_h(px(26.))
        .text_size(font_size(13.))
        .child(sign)
        .child(div().w(px(118.)).flex_shrink_0().truncate().child(text))
        .child(div().flex_1().min_w_0().children(level.is_some().then_some(bar)))
        .child(
            muted(12.)
                .w(px(38.))
                .flex_shrink_0()
                .text_right()
                .children(level),
        )
        .child(switch)
}
