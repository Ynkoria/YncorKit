mod apps;
mod basics;
mod bitrate;
mod camera;
mod keys;
mod replay;
mod screen_size;
mod settings;
mod sound;
mod stage;
mod status;
mod tabs;
mod window;

use crate::main_window::{MainWindow, Page};
use crate::style::*;
use gpui::*;

const COLUMN: f32 = 420.;

impl MainWindow {
    pub fn recorder_page(&self, area: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        let left = column()
            .child(self.recorder_studio(cx))
            .children(self.videos.message.map(|text| self.message_bar(text)))
            .child(self.replay_panel(cx));
        let right = column().child(self.recorder_basics(cx)).child(self.recorder_tabs(cx));
        let columns = div()
            .flex()
            .flex_wrap()
            .flex_shrink_0()
            .items_start()
            .gap(px(16.))
            .child(left)
            .child(right);
        area.child(self.recorder_heading(cx)).child(columns).child(self.recorder_status())
    }

    fn recorder_heading(&self, cx: &mut Context<Self>) -> Div {
        let videos = button("open_videos", ButtonKind::Plain, Some(icon!("video")), self.text("menu.videos"))
            .on_click(cx.listener(|this, _, _, cx| this.go_to(Page::Videos, cx)));
        let details = self.text("plugins.recorder_description");
        page_heading(self.text("menu.recorder"), details, div().child(videos))
    }
}

fn column() -> Div {
    div().flex().flex_col().flex_1().min_w(px(COLUMN)).gap(px(14.))
}
