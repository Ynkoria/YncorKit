use crate::main_window::{MainWindow, RecorderTab};
use crate::style::*;
use crate::wheel::{COUNTDOWNS, VideoOptions};
use gpui::*;
use super::settings::chips;
use yncorkit_video::Codec;

impl MainWindow {
    pub fn recorder_tabs(&self, cx: &mut Context<Self>) -> Div {
        let tabs = [
            ("tab_picture", icon!("display"), "video.picture", RecorderTab::Picture),
            ("tab_sound", icon!("sound"), "video.sounds", RecorderTab::Sound),
            ("tab_more", icon!("sliders"), "video.more", RecorderTab::More),
        ];
        let used = self.preview.tab;
        let tabs = tabs.map(|(id, icon, name, tab)| {
            sliding_segment("recorder_tabs", id, Some(icon), self.text(name), used == tab, highlight_color())
                .flex_1()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.preview.tab = tab;
                    cx.notify();
                }))
        });
        let content = match used {
            RecorderTab::Picture => self.recorder_picture_tab(cx),
            RecorderTab::Sound => self.recorder_sound_tab(cx),
            RecorderTab::More => self.recorder_more_tab(cx),
        };
        panel()
            .flex()
            .flex_col()
            .gap(px(14.))
            .p(px(18.))
            .child(segments().h(px(33.)).children(tabs))
            .child(arrive(("tab", used as usize), [0., 6.], content))
    }

    fn recorder_picture_tab(&self, cx: &mut Context<Self>) -> Div {
        let used = &self.settings.tools.video;
        tab()
            .child(self.video_switch("video.pointer", used.pointer, |used| &mut used.pointer, cx))
            .child(self.video_switch("video.clicks", used.clicks, |used| &mut used.clicks, cx))
            .child(self.camera_section(cx))
    }

    fn recorder_more_tab(&self, cx: &mut Context<Self>) -> Div {
        let used = &self.settings.tools.video;
        let bar = used.shortcut.then(|| {
            self.video_switch("video.shows_bar", used.shows_bar, |used| &mut used.shows_bar, cx)
        });
        let folder = self.video_switch(
            "video.opens_folder",
            used.opens_folder,
            |used| &mut used.opens_folder,
            cx,
        );
        tab()
            .child(self.video_row("video.codec", self.codec_chips(cx)))
            .child(muted(12.).child(self.text("video.format_note")))
            .child(self.video_row("video.countdown", self.countdown_chips(cx)))
            .children(bar)
            .child(folder)
            .child(self.key_section(cx))
    }

    fn countdown_chips(&self, cx: &mut Context<Self>) -> Div {
        let used = self.settings.tools.video.countdown();
        chips().children(COUNTDOWNS.map(|seconds| {
            let text = if seconds == 0 {
                self.text("video.countdown_off")
            } else {
                self.counted_text("video.countdown_seconds", seconds as usize)
            };
            let choose = move |options: &mut VideoOptions| options.countdown = seconds;
            self.video_chip(("countdown", seconds as usize), text, used == seconds, choose, cx)
        }))
    }

    fn codec_chips(&self, cx: &mut Context<Self>) -> Div {
        let used = self.settings.tools.video.codec;
        let known = &self.preview.codecs;
        let is_chosen = used.is_some_and(|codec| known.contains(&codec));
        let automatic = self.video_chip(
            "codec_auto",
            self.text("video.codec_auto"),
            !is_chosen,
            |options| options.codec = None,
            cx,
        );
        let codecs = Codec::ALL.map(|codec| {
            if !known.contains(&codec) {
                return missing_chip(codec.name().into()).into_any_element();
            }
            let choose = move |options: &mut VideoOptions| options.codec = Some(codec);
            let is_used = used == Some(codec);
            self.video_chip(codec.name(), codec.name().into(), is_used, choose, cx)
                .into_any_element()
        });
        chips().child(automatic).children(codecs)
    }
}

pub fn tab() -> Div {
    div().flex().flex_col().gap(px(11.))
}
