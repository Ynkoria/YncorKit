mod choice;
mod header;
mod output;
mod side;
mod sound;
mod stage;
mod timeline;
mod tools;
mod tracks;

use crate::main_window::{Editor, MainWindow};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use stage::room;

impl MainWindow {
    pub fn editor_page(
        &self,
        area: Stateful<Div>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        match self.editor.as_ref().filter(|_| !self.streaming()) {
            Some(editor) => self.film_page(editor, area, window, cx),
            None => self.film_choice(area, cx),
        }
    }

    fn film_page(
        &self,
        editor: &Editor,
        area: Stateful<Div>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let room = room(window);
        let middle = div()
            .flex()
            .flex_shrink_0()
            .gap(px(12.))
            .h(px(room.whole))
            .child(self.editor_side(editor, cx))
            .child(self.editor_stage(editor, &room, cx));
        area.gap(px(12.))
            .py(px(18.))
            .child(self.editor_header(editor, cx))
            .child(middle)
            .child(self.editor_timeline(editor, cx))
    }

    pub fn editor_button(
        &self,
        name: &'static str,
        icon: Svg,
        is_on: bool,
        work: fn(&mut Self, &mut Context<Self>),
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let text = self.text(name);
        icon_button(name, icon, text.clone())
            .tooltip(move |_, cx| hint(text.clone(), cx))
            .when(!is_on, |button| button.opacity(0.4))
            .when(is_on, |button| button.on_click(cx.listener(move |this, _, _, cx| work(this, cx))))
    }
}

fn labelled(text: SharedString, content: impl IntoElement) -> Div {
    div().flex().flex_col().gap(px(6.)).child(muted(12.5).child(text)).child(content)
}

fn chips() -> Div {
    div().flex().flex_wrap().gap(px(6.))
}
