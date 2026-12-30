use crate::main_window::{Editor, MainWindow, Tab, written};
use crate::style::*;
use gpui::*;

impl MainWindow {
    pub fn editor_header(&self, editor: &Editor, cx: &mut Context<Self>) -> Div {
        let back = button("editor_back", ButtonKind::Plain, Some(icon!("back")), self.text("editor.back"))
            .on_click(cx.listener(|this, _, _, cx| this.close_editor(cx)));
        let details = &editor.details;
        let codec = details.codec.map(|codec| format!(" • {}", codec.name())).unwrap_or_default();
        let shape = format!("{}p{}", details.width.min(details.height), editor.film.rate);
        let length = written(editor.film.clock(editor.film.length()), true);
        let texts = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .child(title(15., editor.name.clone()).truncate())
            .child(muted(12.).truncate().child(format!("{length} • {shape}{codec}")));
        let undo = self.editor_button("notes.undo", icon!("undo"), editor.can_undo(), |this, cx| this.undo_film(false, cx), cx);
        let redo = self.editor_button("editor.redo", icon!("redo"), editor.can_redo(), |this, cx| this.undo_film(true, cx), cx);
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(12.))
            .child(back)
            .child(texts)
            .child(div().flex().gap(px(6.)).child(undo).child(redo))
            .child(self.export_state(editor, cx))
    }

    fn export_state(&self, editor: &Editor, cx: &mut Context<Self>) -> Div {
        let row = div().flex().items_center().gap(px(10.));
        let Some(export) = &editor.export else {
            let open = button("open_output", ButtonKind::Primary, Some(icon!("export")), self.text("editor.open_output"));
            return row.child(open.on_click(cx.listener(|this, _, _, cx| this.show_tab(Tab::Output, cx))));
        };
        let percent = export.percent();
        let cancel = button("cancel_export", ButtonKind::Plain, None, self.text("button.cancel"))
            .on_click(cx.listener(|this, _, _, _| this.cancel_export()));
        let bar = div()
            .w(px(120.))
            .h(px(6.))
            .rounded_full()
            .bg(shade(0x20))
            .child(
                div()
                    .h_full()
                    .w(relative(percent as f32 / 100.))
                    .rounded_full()
                    .bg(rgb(highlight_color())),
            );
        row.child(title(13., self.counted_text("editor.exporting", percent))).child(bar).child(cancel)
    }
}
