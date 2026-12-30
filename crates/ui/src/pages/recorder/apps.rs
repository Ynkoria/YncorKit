use crate::main_window::MainWindow;
use crate::style::*;
use crate::wheel::VideoOptions;
use gpui::prelude::*;
use gpui::*;
use super::settings::chips;
use super::sound::{STEP, STEPS, level_row};
use yncorkit_recorder::{AppLevel, PlayingApp};

impl MainWindow {
    pub fn sound_modes(&self, cx: &mut Context<Self>) -> Div {
        let used = &self.settings.tools.video;
        let modes = [
            ("video.mode_whole", (false, false)),
            ("video.mode_front", (true, false)),
            ("video.mode_apps", (false, true)),
        ];
        let modes = modes.map(|(name, mode)| {
            let choose = move |options: &mut VideoOptions| {
                (options.only_app, options.mixer) = mode;
            };
            let is_used = (used.only_app && !used.mixer, used.mixer) == mode;
            self.video_chip(name, self.text(name), is_used, choose, cx)
        });
        self.video_row("video.sound_mode", chips().children(modes))
    }

    pub fn app_mixer(&self, cx: &mut Context<Self>) -> Div {
        let list = div().flex().flex_col().gap(px(8.));
        if self.streaming() {
            return list.child(muted(12.).child(self.text("privacy.hidden_while_streaming")));
        }
        let Some(apps) = &self.preview.apps else {
            return list.child(muted(12.).child(self.text("video.busy")));
        };
        let rows: Vec<_> =
            apps.iter().enumerate().map(|(index, app)| self.app_line(index, app, cx)).collect();
        list.children(rows)
            .children(apps.is_empty().then(|| muted(12.).child(self.text("video.apps_none"))))
            .child(muted(12.).child(self.text("video.apps_note")))
    }

    fn app_line(&self, index: usize, app: &PlayingApp, cx: &mut Context<Self>) -> Div {
        let AppLevel { name, is_on, volume } = self.settings.tools.video.app_level(&app.name);
        let text = SharedString::from(app.title().to_owned());
        let main = cx.entity();
        let changed = name.clone();
        let set = move |step: &usize, _: &mut Window, cx: &mut App| {
            let volume = (step * STEP) as u32;
            main.update(cx, |this, cx| this.change_app(&changed, |app| app.volume = volume, cx));
        };
        let step = (volume as usize / STEP).min(STEPS - 1);
        let bar = slider(("app_volume", index), text.clone(), STEPS, step, highlight_color(), set);
        let switch = switch(("app_sound", index), is_on, text.clone()).on_click(cx.listener(
            move |this, _, _, cx| this.change_app(&name, |app| app.is_on ^= true, cx),
        ));
        let color = if app.is_playing { rgb(good_color()) } else { shade(0x30) };
        let sign = div().flex().justify_center().w(px(17.)).flex_shrink_0();
        let sign = sign.child(div().size(px(8.)).rounded_full().bg(color));
        let level = is_on.then(|| self.counted_text("system.percent", volume as usize));
        level_row(sign, text, level, bar, switch)
    }

    fn change_app(&mut self, name: &str, change: impl Fn(&mut AppLevel), cx: &mut Context<Self>) {
        self.change_tools(
            |tools| {
                let mut level = tools.video.app_level(name);
                change(&mut level);
                tools.video.app_levels.retain(|known| known.name != name);
                tools.video.app_levels.push(level);
            },
            cx,
        );
    }
}
