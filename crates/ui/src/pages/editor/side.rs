use crate::main_window::{Editor, MAX_SHOWN, MainWindow, Tab, written};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use yncorkit_editor::Piece;

pub const SIDE: f32 = 300.;

const TILE: (f32, f32) = (131., 74.);
const PICTURES: f32 = 12.;

impl MainWindow {
    pub fn editor_side(&self, editor: &Editor, cx: &mut Context<Self>) -> Div {
        let tabs = [
            ("tab_media", icon!("film"), "editor.media", Tab::Media),
            ("tab_sound", icon!("sound"), "video.sounds", Tab::Sound),
            ("tab_picture", icon!("picture"), "video.picture", Tab::Picture),
            ("tab_output", icon!("export"), "editor.output", Tab::Output),
        ];
        let tabs = tabs.map(|(id, icon, name, tab)| {
            let text = self.text(name);
            let is_used = editor.tab == tab;
            let shown = if is_used { text.clone() } else { SharedString::default() };
            sliding_segment("editor_tabs", id, Some(icon), shown, is_used, highlight_color())
                .aria_label(text.clone())
                .tooltip(move |_, cx| hint(text.clone(), cx))
                .on_click(cx.listener(move |this, _, _, cx| this.show_tab(tab, cx)))
        });
        let content = match editor.tab {
            Tab::Media => self.media_tab(editor, cx),
            Tab::Sound => self.sound_tab(editor, cx),
            Tab::Picture => self.picture_tab(editor, cx),
            Tab::Output => self.output_tab(editor, cx),
        };
        let footer = (editor.tab == Tab::Output).then(|| self.export_button(editor, cx));
        panel()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(12.))
            .w(px(SIDE))
            .p(px(12.))
            .child(segments().flex_shrink_0().children(tabs))
            .child(
                div()
                    .id("editor_side")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .gap(px(12.))
                    .overflow_y_scroll()
                    .child(arrive(("tab", editor.tab as usize), [0., 6.], content)),
            )
            .children(footer)
    }

    fn media_tab(&self, editor: &Editor, cx: &mut Context<Self>) -> Div {
        let selected = editor.selected();
        let pieces = editor.film.pieces.iter().enumerate();
        let tiles: Vec<_> = pieces
            .map(|(index, piece)| self.piece_tile(editor, piece, index, index == selected, cx))
            .collect();
        let is_adding = editor.is_adding;
        let add = tile("editor.add", self.text("editor.add"))
            .flex_col()
            .gap(px(6.))
            .border_dashed()
            .child(icon!("plus").size(px(20.)).text_color(rgb(highlight_color())))
            .child(muted(12.).child(self.text("editor.add")))
            .on_click(cx.listener(move |this, _, _, cx| this.show_additions(!is_adding, cx)));
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(div().flex().flex_wrap().gap(px(10.)).children(tiles).child(add))
            .children(is_adding.then(|| self.additions(cx)))
            .child(muted(12.).child(self.text("editor.trim_hint")))
    }

    fn additions(&self, cx: &mut Context<Self>) -> Div {
        let videos = self.videos.list.iter().flatten().take(MAX_SHOWN).enumerate();
        let rows: Vec<_> = videos
            .map(|(index, video)| {
                let path = video.path.clone();
                menu_row(("addition", index), video.name.clone().into(), false)
                    .on_click(cx.listener(move |this, _, _, cx| this.add_to_film(path.clone(), cx)))
            })
            .collect();
        div()
            .flex()
            .flex_col()
            .p(px(5.))
            .rounded(corner_size(9.))
            .border_1()
            .border_color(line_color())
            .when(rows.is_empty(), |list| {
                list.child(muted(12.).child(self.text("editor.no_recordings")))
            })
            .children(rows)
    }

    fn piece_tile(
        &self,
        editor: &Editor,
        piece: &Piece,
        index: usize,
        is_selected: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let start = editor.film.start_of(index);
        let picture = editor.strips.get(piece.path.as_ref()).map(|image| {
            let part = piece.start as f32 / piece.count.max(1) as f32;
            let number = (part * PICTURES).floor().min(PICTURES - 1.);
            img(image.clone())
                .absolute()
                .top_0()
                .left(px(-number * TILE.0))
                .w(px(PICTURES * TILE.0))
                .h_full()
                .object_fit(ObjectFit::Fill)
        });
        let label = |text: SharedString| {
            div()
                .absolute()
                .bottom(px(5.))
                .px(px(6.))
                .rounded(corner_size(5.))
                .bg(faded(surface_color(), 0xd8))
                .text_size(font_size(11.5))
                .child(text)
        };
        let name = self.counted_text("editor.piece", index + 1);
        tile(("piece", index), name.clone())
            .when(is_selected, |tile| tile.border_color(rgb(highlight_color())))
            .children(picture)
            .child(label(name).left(px(5.)))
            .child(label(written(editor.film.clock(editor.film.length_of(piece)), true).into()).right(px(5.)))
            .on_click(cx.listener(move |this, _, _, cx| this.move_film(start, cx)))
    }

    fn picture_tab(&self, editor: &Editor, cx: &mut Context<Self>) -> Div {
        let wide = |id, icon, name| {
            button(id, ButtonKind::Plain, Some(icon), self.text(name)).w_full()
        };
        let crop = if editor.film.crop.is_some() {
            wide("crop", icon!("scan"), "editor.crop_reset")
                .on_click(cx.listener(|this, _, _, cx| this.crop_film(None, cx)))
        } else {
            wide("crop", icon!("scan"), "editor.crop")
                .when(editor.is_cropping, |button| button.border_color(rgb(highlight_color())))
                .on_click(cx.listener(|this, _, _, cx| this.toggle_crop(cx)))
        };
        let frame = wide("save_picture", icon!("camera"), "editor.picture")
            .on_click(cx.listener(|this, _, _, cx| this.save_film_picture(cx)));
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(crop)
            .child(muted(12.).child(self.text("editor.crop_hint")))
            .child(frame)
    }

    fn toggle_crop(&mut self, cx: &mut Context<Self>) {
        if let Some(editor) = &mut self.editor {
            editor.is_cropping = !editor.is_cropping;
            editor.dragged = None;
            cx.notify();
        }
    }
}

fn tile(id: impl Into<ElementId>, name: SharedString) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(name)
        .tab_index(0)
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .w(px(TILE.0))
        .h(px(TILE.1))
        .overflow_hidden()
        .rounded(corner_size(8.))
        .border_1()
        .border_color(rgb(tone(0x505157)))
        .bg(shade(0x0c))
        .cursor_pointer()
        .hover(|style| style.border_color(rgb(accent_color())))
        .focus_visible(|style| style.border_color(rgb(accent_color())))
}
