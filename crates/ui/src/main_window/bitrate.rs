use gpui::*;
use super::MainWindow;
use crate::text_box::{Changed, Submitted, TextBox};
use crate::wheel::BITRATES;

pub struct BitrateBox {
    pub input: Entity<TextBox>,
    _subscriptions: [Subscription; 3],
}

impl BitrateBox {
    pub fn new(
        saved: Option<u32>,
        hint: SharedString,
        window: &mut Window,
        cx: &mut Context<MainWindow>,
    ) -> Self {
        let input = cx.new(|cx| TextBox::writing(hint, cx).compact());
        if let Some(bitrate) = saved {
            input.update(cx, |input, cx| input.set_text(&bitrate.to_string(), cx));
        }
        let focus = input.read(cx).focus.clone();
        let _subscriptions = [
            cx.subscribe(&input, |this, _, _: &Changed, cx| {
                let written = this.written_bitrate(cx);
                if let Some(bitrate) = written.filter(|bitrate| BITRATES.contains(bitrate)) {
                    this.change_bitrate(bitrate, cx);
                }
            }),
            cx.subscribe(&input, |this, _, _: &Submitted, cx| this.finish_bitrate(cx)),
            cx.on_blur(&focus, window, |this, _, cx| this.finish_bitrate(cx)),
        ];
        Self { input, _subscriptions }
    }
}

impl MainWindow {
    pub fn change_bitrate(&mut self, bitrate: u32, cx: &mut Context<Self>) {
        let bitrate = bitrate.clamp(*BITRATES.start(), *BITRATES.end());
        if self.settings.tools.video.bitrate != Some(bitrate) {
            self.change_tools(|tools| tools.video.bitrate = Some(bitrate), cx);
        }
        if self.written_bitrate(cx) != Some(bitrate) {
            self.bitrate.input.update(cx, |input, cx| input.set_text(&bitrate.to_string(), cx));
        }
    }

    fn written_bitrate(&self, cx: &App) -> Option<u32> {
        self.bitrate.input.read(cx).text().trim().parse().ok()
    }

    fn finish_bitrate(&mut self, cx: &mut Context<Self>) {
        if let Some(saved) = self.settings.tools.video.bitrate() {
            let bitrate = self.written_bitrate(cx).unwrap_or(saved);
            self.change_bitrate(bitrate, cx);
        }
    }
}
