use crate::language::format_size;
use crate::main_window::MainWindow;
use crate::style::*;
use crate::wheel::BITRATES;
use gpui::*;

const NUMBER: f32 = 52.;

impl MainWindow {
    pub fn bitrate_line(&self, bitrate: u32, cx: &mut Context<Self>) -> Div {
        let (first, last) = (*BITRATES.start(), *BITRATES.end());
        let bar = slider(
            "bitrate",
            self.text("video.bitrate"),
            (last - first) as usize + 1,
            (bitrate - first) as usize,
            highlight_color(),
            cx.listener(move |this, step: &usize, _, cx| {
                this.change_bitrate(first + *step as u32, cx);
            }),
        );
        let number = div().w(px(NUMBER)).flex_shrink_0().child(self.bitrate.input.clone());
        let line = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .child(bar.flex_1().min_w_0())
            .child(number)
            .child(muted(12.5).flex_shrink_0().child("Mbps"));
        let size = self.settings.tools.video.minute_size().unwrap_or_default();
        let cost = self.text("video.bitrate_cost");
        let cost = cost.replace("{size}", &format_size(&self.translation, size));
        div()
            .flex()
            .flex_col()
            .gap(px(7.))
            .child(self.video_row("video.bitrate", line))
            .child(muted(12.).child(cost))
    }
}
