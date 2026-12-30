use crate::main_window::MainWindow;
use crate::style::*;
use crate::wheel::{Preset, VideoOptions};
use gpui::*;
use super::settings::chips;
use yncorkit_video::{Level, Quality, RATES};

impl MainWindow {
    pub fn recorder_basics(&self, cx: &mut Context<Self>) -> Div {
        let used = &self.settings.tools.video;
        let levels = Level::ALL.map(|level| {
            let choose = move |options: &mut VideoOptions| options.level = level;
            self.video_chip(level.name(), level.name().into(), used.level == level, choose, cx)
        });
        let rates = RATES.map(|rate| {
            let choose = move |options: &mut VideoOptions| options.rate = rate;
            let id = ("rate", rate as usize);
            self.video_chip(id, rate.to_string().into(), used.rate() == rate, choose, cx)
        });
        let presets = Preset::ALL.map(|preset| {
            let choose = move |options: &mut VideoOptions| options.use_preset(preset);
            let name = self.text(&format!("video.preset_{}", preset.name()));
            let is_used = used.preset() == Some(preset);
            self.video_chip(("preset", preset as usize), name, is_used, choose, cx)
        });
        let heading = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(icon!("gear").size(px(18.)).text_color(rgb(highlight_color())))
            .child(title(15., self.text("video.settings_title")));
        panel()
            .flex()
            .flex_col()
            .gap(px(13.))
            .p(px(18.))
            .child(heading)
            .child(self.video_row("video.preset", chips().children(presets)))
            .child(self.video_row("video.size", chips().children(levels)))
            .children(self.smaller_screen_note())
            .child(self.video_row("video.rate", chips().children(rates)))
            .child(self.video_row("video.quality", self.quality_chips(cx)))
            .child(self.quality_details(cx))
            .child(self.sound_lines(cx).pt(px(12.)).border_t_1().border_color(line_color()))
    }

    fn quality_chips(&self, cx: &mut Context<Self>) -> Div {
        let used = &self.settings.tools.video;
        let is_custom = used.bitrate().is_some();
        let qualities = Quality::ALL.map(|quality| {
            let name = match quality {
                Quality::Small => "video.quality_small",
                Quality::Balanced => "video.quality_auto",
                Quality::High => "video.quality_high",
            };
            let choose = move |options: &mut VideoOptions| {
                (options.quality, options.bitrate) = (quality, None);
            };
            let is_used = !is_custom && used.quality == quality;
            self.video_chip(quality.name(), self.text(name), is_used, choose, cx)
        });
        let custom = chip("quality_custom", self.text("video.quality_custom"), is_custom).on_click(
            cx.listener(|this, _, _, cx| {
                let options = &this.settings.tools.video;
                let bitrate = options.bitrate().unwrap_or_else(|| options.fitting_bitrate());
                this.change_bitrate(bitrate, cx);
            }),
        );
        chips().children(qualities).child(custom)
    }

    fn quality_details(&self, cx: &mut Context<Self>) -> Div {
        match self.settings.tools.video.bitrate() {
            Some(bitrate) => self.bitrate_line(bitrate, cx),
            None => muted(12.).child(self.text("video.quality_note")),
        }
    }
}
