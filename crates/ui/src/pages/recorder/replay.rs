use crate::main_window::MainWindow;
use crate::style::*;
use crate::wheel::{REPLAY_LENGTHS, VideoOptions};
use gpui::prelude::*;
use gpui::*;
use super::settings::chips;

impl MainWindow {
    pub fn replay_panel(&self, cx: &mut Context<Self>) -> Div {
        let options = &self.settings.tools.video;
        let lengths = REPLAY_LENGTHS.map(|seconds| {
            let text = self.counted_text("video.countdown_seconds", seconds as usize);
            let choose = move |options: &mut VideoOptions| options.replay_seconds = seconds;
            let is_used = options.replay_seconds() == seconds;
            self.video_chip(("replay", seconds as usize), text, is_used, choose, cx)
        });
        let lengths = self.video_row("replay.length", chips().children(lengths));
        panel()
            .flex()
            .flex_col()
            .gap(px(12.))
            .p(px(18.))
            .child(self.replay_heading(cx))
            .child(muted(12.5).child(self.text("replay.details")))
            .child(lengths)
            .children(self.replay.is_running().then(|| self.replay_button(cx)))
    }

    fn replay_heading(&self, cx: &mut Context<Self>) -> Div {
        let is_running = self.replay.is_running();
        let is_wanted = self.replay.is_wanted();
        let state = match (is_running, is_wanted) {
            (true, _) => "replay.on",
            (false, true) if self.filming.is_working() => "replay.waiting",
            (false, true) => "video.busy",
            (false, false) => "replay.off",
        };
        let color = if is_running { alert_color() } else { muted_color() };
        let name = self.text("replay.title");
        let switch = switch("replay", is_wanted, name.clone())
            .on_click(cx.listener(|this, _, _, cx| this.toggle_replay(cx)));
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(icon!("undo").size(px(18.)).text_color(rgb(highlight_color())))
            .child(title(15., name).flex_1().truncate())
            .child(div().size(px(8.)).rounded_full().bg(rgb(color)))
            .child(muted(12.).child(self.text(state)))
            .child(switch)
    }

    fn replay_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let seconds = self.settings.tools.video.replay_seconds() as usize;
        let is_saving = self.replay.is_saving();
        let text = if is_saving {
            self.text("video.saving")
        } else {
            let key = self.settings.tools.video.replay_key().text();
            format!("{} • {key}", self.counted_text("replay.save", seconds)).into()
        };
        button("save_replay", ButtonKind::Primary, Some(icon!("download")), text)
            .w_full()
            .when(is_saving, |button| button.opacity(0.5))
            .on_click(cx.listener(|this, _, _, cx| this.save_replay(cx)))
    }
}
