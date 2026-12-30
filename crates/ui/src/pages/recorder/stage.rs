use crate::main_window::{MainWindow, written};
use crate::style::*;
use super::screen_size::size_text;
use crate::wheel::Target;
use gpui::prelude::*;
use gpui::*;

const STAGE: f32 = 16. / 9.;

impl MainWindow {
    pub fn recorder_studio(&self, cx: &mut Context<Self>) -> Div {
        let targets = (!self.filming.is_active()).then(|| self.recorder_targets(cx));
        let windows = (!self.filming.is_active()).then(|| self.window_choice(cx)).flatten();
        panel()
            .flex()
            .flex_col()
            .gap(px(12.))
            .p(px(12.))
            .child(self.recorder_stage())
            .children(targets)
            .children(windows)
            .child(self.recorder_buttons(cx))
    }

    fn recorder_stage(&self) -> Div {
        let is_active = self.filming.is_active();
        let content = match &self.preview.picture {
            Some(picture) if !is_active => img(picture.clone())
                .size_full()
                .object_fit(ObjectFit::Contain)
                .into_any_element(),
            _ => {
                let name = match is_active {
                    true => "video.recording",
                    false if self.streaming() => "privacy.hidden_while_streaming",
                    false => "video.preview_wait",
                };
                muted(13.).child(self.text(name)).into_any_element()
            }
        };
        div()
            .relative()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .w_full()
            .aspect_ratio(STAGE)
            .rounded(corner_size(12.))
            .overflow_hidden()
            .border_1()
            .border_color(faded(highlight_color(), 0xa0))
            .bg(rgb(0x0b0b0d))
            .shadow(glow(glow_color(), 0x30, 14.))
            .child(content)
            .child(plate().top(px(10.)).left(px(10.)).text_size(font_size(12.)).child(self.recorder_format()))
            .child(plate().top(px(10.)).right(px(10.)).child(self.recorder_time()))
    }

    pub fn recorder_format(&self) -> String {
        let options = &self.settings.tools.video;
        let codec = options.codec.filter(|codec| self.preview.codecs.contains(codec));
        let codec = codec.or(self.preview.codecs.first().copied());
        let codec = codec.map(|codec| format!(" • {}", codec.name())).unwrap_or_default();
        let bitrate = options.bitrate().map(|bitrate| format!(" • {bitrate} Mbps")).unwrap_or_default();
        let size = self.smaller_screen().map_or_else(|| options.level.name().to_owned(), size_text);
        format!("{size} • {} FPS{codec}{bitrate}", options.rate())
    }

    fn recorder_time(&self) -> Div {
        let is_live = self.filming.is_active() && !self.filming.is_paused();
        let color = if is_live { alert_color() } else { muted_color() };
        div()
            .flex()
            .items_center()
            .gap(px(6.))
            .text_size(font_size(12.))
            .child(div().size(px(8.)).rounded_full().bg(rgb(color)))
            .child(written(self.filming.length(), true))
    }

    fn recorder_targets(&self, cx: &mut Context<Self>) -> Div {
        let used = self.settings.tools.video.target;
        let targets = [
            ("target_screen", icon!("display"), "video.target_screen", Target::Screen),
            ("target_window", icon!("window"), "video.target_window", Target::Window),
            ("target_area", icon!("scan"), "video.choose_area", Target::Area),
        ];
        let targets = targets.map(|(id, icon, name, target)| {
            let (text, is_used) = (self.text(name), used == target);
            sliding_segment("targets", id, Some(icon), text, is_used, highlight_color()).on_click(
                cx.listener(move |this, _, _, cx| {
                    this.change_tools(|tools| tools.video.target = target, cx);
                }),
            )
        });
        segments().h(px(33.)).children(targets.map(|target| target.flex_1()))
    }

    fn recorder_buttons(&self, cx: &mut Context<Self>) -> Div {
        let row = div().flex().flex_shrink_0().items_center().gap(px(10.));
        if self.filming.is_busy() {
            return row.h(px(40.)).child(muted(13.).child(self.text("video.busy")));
        }
        if self.filming.is_active() {
            let (icon, name) = if self.filming.is_paused() {
                (icon!("play"), "media.play")
            } else {
                (icon!("pause"), "media.pause")
            };
            let stop = wide("stop_video", icon!("stop"), self.text("video.stop"));
            let pause = tall(button("pause_video", ButtonKind::Plain, Some(icon), self.text(name)));
            return row
                .child(stop.on_click(cx.listener(|this, _, _, cx| this.finish_video(cx))))
                .child(pause.on_click(cx.listener(|this, _, _, cx| {
                    this.filming.toggle_pause();
                    cx.notify();
                })));
        }
        let start = wide("start_video", icon!("record"), self.text("video.start"));
        let frame = button("save_frame", ButtonKind::Plain, Some(icon!("camera")), self.text("video.frame"));
        row.child(start.on_click(cx.listener(|this, _, _, cx| this.record_chosen(true, cx))))
            .child(tall(frame).on_click(cx.listener(|this, _, _, cx| this.save_frame(cx))))
    }
}

fn wide(id: &'static str, icon: Svg, text: SharedString) -> Stateful<Div> {
    tall(button(id, ButtonKind::Primary, Some(icon), text)).flex_1()
}

fn tall(button: Stateful<Div>) -> Stateful<Div> {
    button.h(px(40.)).text_size(font_size(14.5))
}

fn plate() -> Div {
    div()
        .absolute()
        .px(px(10.))
        .py(px(4.))
        .rounded(corner_size(7.))
        .border_1()
        .border_color(line_color())
        .bg(faded(surface_color(), 0xd8))
}
