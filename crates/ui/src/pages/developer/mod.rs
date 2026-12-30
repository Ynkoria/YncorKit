mod blocks;
mod editor;
mod list;
mod palette;
mod side;

use crate::main_window::MainWindow;
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use yncorkit_mods::{Group, Piece};

const LEAST_HEIGHT: f32 = 420.;

pub struct Ghost {
    text: SharedString,
    color: u32,
}

impl Ghost {
    pub fn new(text: SharedString, color: u32) -> Self {
        Self { text, color }
    }
}

impl Render for Ghost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(12.))
            .py(px(7.))
            .rounded(corner_size(7.))
            .bg(rgb(self.color))
            .font(app_font())
            .text_size(font_size(13.))
            .text_color(white())
            .child(self.text.clone())
    }
}

fn group_color(group: Group) -> u32 {
    match group {
        Group::Start => 0x9a7414,
        Group::Decide => 0x8263b0,
        Group::Show => 0x2f807a,
        Group::Windows => 0x4470b0,
        Group::File => 0xb35a3c,
    }
}

impl MainWindow {
    pub fn developer_page(&self, area: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        let area = area.child(self.developer_heading(cx)).children(self.developer_message());
        if self.developer.shows_list {
            return area.child(self.mod_list(cx));
        }
        area.child(
            div()
                .flex()
                .flex_1()
                .min_h(px(LEAST_HEIGHT))
                .gap(px(12.))
                .child(self.palette(cx))
                .child(self.workspace(cx))
                .child(self.mod_side(cx)),
        )
    }

    fn developer_heading(&self, cx: &mut Context<Self>) -> Div {
        let shows_list = self.developer.shows_list;
        let undo = self.developer.can_undo().then(|| {
            button("undo_mod", ButtonKind::Plain, None, self.text("mods.undo"))
                .on_click(cx.listener(|this, _, _, cx| this.undo_mod_change(cx)))
        });
        let usage = button("own_use", ButtonKind::Plain, Some(icon!("pulse")), self.text("own_use.open"))
            .on_click(cx.listener(|this, _, _, cx| this.show_own_use(true, cx)));
        let new = button("new_mod", ButtonKind::Plain, None, self.text("mods.new"))
            .on_click(cx.listener(|this, _, _, cx| this.open_mod(None, cx)));
        let list = if shows_list { "mods.back" } else { "mods.list" };
        let list = button("mod_list", ButtonKind::Plain, None, self.text(list))
            .on_click(cx.listener(|this, _, _, cx| this.toggle_mod_list(cx)));
        let name = (!shows_list).then(|| div().w(px(250.)).child(self.developer.name.clone()));
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(10.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(title(22., self.text("menu.developer")))
                    .child(muted(12.5).truncate().child(self.text("mods.description"))),
            )
            .children(name)
            .children(undo)
            .children(shows_list.then_some(usage))
            .child(new)
            .child(list)
    }

    fn developer_message(&self) -> Option<Div> {
        let name = self.developer.message?;
        Some(self.message_bar(&format!("mods.message.{name}")))
    }

    fn piece_text(&self, piece: Piece) -> SharedString {
        self.text(&format!("mods.piece.{}", piece.name()))
    }

    fn ghost(&self, piece: Piece) -> impl Fn(&mut App) -> Entity<Ghost> + 'static {
        let (text, color) = (self.piece_text(piece), group_color(piece.group()));
        move |cx| cx.new(|_| Ghost::new(text.clone(), color))
    }
}
