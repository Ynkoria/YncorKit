use crate::main_window::{Editor, MainWindow, ZOOMS};
use crate::style::*;
use gpui::*;
use yncorkit_editor::SPEEDS;

const COUNT: f32 = 130.;

impl MainWindow {
    pub fn editor_tools(&self, editor: &Editor, cx: &mut Context<Self>) -> Div {
        let count = editor.film.pieces.len();
        let selected = editor.selected();
        let cutting = div()
            .flex()
            .gap(px(6.))
            .child(self.editor_button("editor.split", icon!("scissors"), true, Self::split_film, cx))
            .child(self.editor_button("editor.start_here", icon!("mark-start"), true, Self::start_film_here, cx))
            .child(self.editor_button("editor.end_here", icon!("mark-end"), true, Self::end_film_here, cx))
            .child(self.editor_button("editor.remove", icon!("trash"), count > 1, Self::cut_piece, cx))
            .child(self.editor_button("editor.earlier", icon!("previous"), selected > 0, |this, cx| this.shift_piece(false, cx), cx))
            .child(self.editor_button("editor.later", icon!("next"), selected + 1 < count, |this, cx| this.shift_piece(true, cx), cx));
        let zoom = cx.listener(|this, zoom: &usize, _, cx| this.zoom_film(*zoom, cx));
        let name = self.text("editor.zoom");
        let zoom = slider("editor_zoom", name, ZOOMS, editor.zoom, highlight_color(), zoom);
        let zoom = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(icon!("search").size(px(15.)).text_color(rgb(muted_color())))
            .child(zoom.w(px(130.)));
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(14.))
            .child(cutting)
            .child(self.speeds(editor, cx))
            .child(div().flex_1())
            .child(zoom)
            .child(
                title(13.5, self.frame_count(editor))
                    .min_w(px(COUNT))
                    .text_right()
                    .text_color(rgb(highlight_color())),
            )
    }

    fn frame_count(&self, editor: &Editor) -> SharedString {
        let text = self.text("editor.frame").replace("{total}", &editor.film.length().to_string());
        text.replace("{count}", &(editor.frame + 1).to_string()).into()
    }

    fn speeds(&self, editor: &Editor, cx: &mut Context<Self>) -> Div {
        let used = editor.piece().map_or(100, |piece| piece.speed);
        let speeds = SPEEDS.map(|speed| {
            let text = format!("{}x", f64::from(speed) / 100.).into();
            let id = ("speed", speed as usize);
            sliding_segment("speeds", id, None, text, used == speed, highlight_color())
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.change_piece("speed", cx, |piece| piece.speed = speed);
                }))
        });
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(muted(12.5).child(self.text("editor.speed")))
            .child(segments().children(speeds))
    }
}
