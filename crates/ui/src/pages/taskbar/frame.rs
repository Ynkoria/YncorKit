use super::decor::PICTURE;
use super::rows::{Range, chips, row, rows};
use crate::main_window::{Hue, MainWindow};
use crate::style::*;
use crate::taskbar::settings::{FRAME, FrameStyle, Near, OFFSET, Room, Span};
use crate::taskbar::visuals::frames::Figure;
use gpui::prelude::*;
use gpui::*;

const THICK: Range = Range::new("frame_thickness", FRAME, 2, "px");
const INSET: Range = Range::new("inset", OFFSET, 10, "px");
const SHADOW: Range = Range::new("frame_shadow", [0, 100], 5, "percent");
const HUES: [Hue; 3] = [Hue::FrameFirst, Hue::FrameSecond, Hue::FrameThird];
const SIDES: [&str; 4] = ["left", "top", "right", "bottom"];

impl MainWindow {
    pub fn frame_basics(&self, cx: &mut Context<Self>) -> Div {
        let style = &self.settings.taskbar.frame;
        let toggle = |this: &mut Self, is_on, cx: &mut Context<Self>| this.toggle_frame(is_on, cx);
        rows()
            .child(self.switch_row("frame_on", style.enabled, toggle, cx))
            .child(muted(12.5).child(self.text("taskbar.frame_note")))
            .child(self.held_slider(&THICK, |style: &mut FrameStyle| &mut style.thickness, cx))
    }

    pub fn frame_models(&self, cx: &mut Context<Self>) -> Div {
        let style = &self.settings.taskbar.frame;
        let choose = |this: &mut Self, variant, cx: &mut Context<Self>| {
            this.change_held(|style: &mut FrameStyle| style.variant = variant, cx);
        };
        let name = format!("taskbar.figure_variant.{}", style.figure.name());
        rows().child(self.figure_picker(cx)).child(self.decor_variants(&name, style.variant, choose, cx))
    }

    pub fn frame_colors(&self, cx: &mut Context<Self>) -> Div {
        self.decor_colors::<FrameStyle>(&self.settings.taskbar.frame.music, HUES, cx)
    }

    pub fn frame_motion(&self, cx: &mut Context<Self>) -> Div {
        let music = &self.settings.taskbar.frame.music;
        self.decor_motion(music, |style: &mut FrameStyle| &mut style.is_private, cx)
    }

    pub fn frame_places(&self, cx: &mut Context<Self>) -> Div {
        let style = &self.settings.taskbar.frame;
        let set_span = |style: &mut FrameStyle, wanted| style.span = wanted;
        let set_room = |style: &mut FrameStyle, wanted| style.room = wanted;
        let set_near = |style: &mut FrameStyle, wanted| style.near = wanted;
        let list = rows()
            .child(self.held_choices("span", Span::ALL, Span::name, style.span, set_span, cx))
            .child(self.side_picker(cx))
            .child(self.held_slider(&INSET, |style: &mut FrameStyle| &mut style.inset, cx));
        if !self.bar.shows_more {
            return list;
        }
        let room = (style.span != Span::Window)
            .then(|| self.held_choices("room", Room::ALL, Room::name, style.room, set_room, cx));
        list.children(room)
            .child(self.held_slider(&SHADOW, |style: &mut FrameStyle| &mut style.shadow, cx))
            .child(self.held_choices("near", Near::ALL, Near::name, style.near, set_near, cx))
    }

    fn side_picker(&self, cx: &mut Context<Self>) -> Div {
        let used = self.settings.taskbar.frame.sides;
        let sides = SIDES.into_iter().enumerate().map(|(place, name)| {
            let text = self.text(&format!("taskbar.frame_side.{name}"));
            chip(("frame_side", place), text, used[place]).on_click(cx.listener(move |this, _, _, cx| {
                this.change_held(|style: &mut FrameStyle| style.sides[place] = !style.sides[place], cx);
            }))
        });
        row(self.text("taskbar.frame_side.title"), chips().justify_end().children(sides.collect::<Vec<_>>()))
    }

    fn figure_picker(&self, cx: &mut Context<Self>) -> Div {
        let used = self.settings.taskbar.frame.figure;
        let tiles = Figure::ALL.iter().map(|figure| {
            let (figure, name) = (*figure, figure.name());
            let picture = self.bar.decor_stills.borrow_mut().frame(figure, PICTURE);
            let text = self.text(&format!("taskbar.figure.{name}"));
            let choose = move |this: &mut Self, cx: &mut Context<Self>| {
                this.change_held(|style: &mut FrameStyle| style.choose_figure(figure), cx);
            };
            self.decor_tile(("figure", figure as usize), text, picture, used == figure, choose, cx)
        });
        div().flex().flex_wrap().gap(px(9.)).children(tiles.collect::<Vec<_>>())
    }
}
