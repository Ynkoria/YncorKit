use crate::feature::Feature;
use crate::main_window::{MAX_SHOWN, MainWindow, Page};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;

impl MainWindow {
    pub fn film_choice(&self, area: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        let heading = div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(6.))
            .child(title(22., self.text("menu.editor")))
            .child(muted(12.5).child(self.text("editor.choose_hint")));
        let area = area.child(heading);
        if self.streaming() {
            let hidden = self.text("privacy.hidden_while_streaming");
            return area.child(muted(13.).child(hidden));
        }
        let Some(all) = &self.videos.list else {
            return area;
        };
        if all.is_empty() {
            return area.child(self.no_recordings(cx));
        }
        let videos = all.iter().take(MAX_SHOWN).enumerate();
        let cards: Vec<_> = videos.map(|(index, video)| self.film_card(video, index, cx)).collect();
        area.child(div().flex().flex_wrap().flex_shrink_0().gap(px(14.)).children(cards))
    }

    fn no_recordings(&self, cx: &mut Context<Self>) -> Div {
        let recorder = self.has(Feature::Recorder).then(|| {
            button("open_recorder", ButtonKind::Primary, Some(icon!("record")), self.text("menu.recorder"))
                .on_click(cx.listener(|this, _, _, cx| this.go_to(Page::Recorder, cx)))
        });
        panel()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_between()
            .gap(px(14.))
            .p(px(20.))
            .child(muted(13.5).child(self.text("editor.no_recordings")))
            .children(recorder)
    }
}
