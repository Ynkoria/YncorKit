use crate::main_window::{Dragged, MainWindow};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::group_color;
use yncorkit_mods::{Group, Piece};

impl MainWindow {
    pub fn palette(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let mut groups = Vec::new();
        for group in Group::ALL {
            let mark = div().size(px(9.)).rounded(px(3.)).bg(rgb(group_color(group)));
            let heading = div()
                .flex()
                .items_center()
                .gap(px(7.))
                .child(mark)
                .child(title(12.5, self.text(&format!("mods.group.{}", group.name()))));
            let pieces: Vec<_> =
                group.pieces().iter().map(|piece| self.palette_piece(*piece, cx)).collect();
            groups.push(
                div().flex().flex_col().flex_shrink_0().gap(px(4.)).child(heading).children(pieces),
            );
        }
        panel()
            .id("palette")
            .flex()
            .flex_col()
            .flex_shrink_0()
            .w(px(214.))
            .gap(px(11.))
            .p(px(12.))
            .overflow_y_scroll()
            .children(groups)
    }

    fn palette_piece(&self, piece: Piece, cx: &mut Context<Self>) -> Stateful<Div> {
        let text = self.piece_text(piece);
        let color = group_color(piece.group());
        let ghost = self.ghost(piece);
        div()
            .id(piece.name())
            .role(Role::Button)
            .aria_label(text.clone())
            .tab_index(0)
            .flex()
            .items_center()
            .h(px(27.))
            .pr(px(8.))
            .gap(px(8.))
            .rounded(corner_size(6.))
            .border_1()
            .border_color(rgb(tone(0x47474d)))
            .bg(rgb(tone(0x33333a)))
            .text_size(font_size(12.5))
            .cursor_pointer()
            .hover(|style| style.bg(rgb(tone(0x43434b))))
            .focus_visible(|style| style.border_color(rgb(highlight_color())))
            .child(div().w(px(4.)).h_full().rounded_l(corner_size(5.)).bg(rgb(color)))
            .child(div().flex_1().min_w_0().truncate().child(text))
            .child(muted(11.5).child(piece.operation().points().to_string()))
            .on_drag(Dragged::New(piece), move |_, _, _, cx| ghost(cx))
            .on_click(cx.listener(move |this, _, _, cx| this.add_piece(piece, cx)))
    }
}
