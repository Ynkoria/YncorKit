use super::decor::PICTURE;
use super::picks::Pick;
use super::rows::{Range, aside, rows};
use crate::main_window::{Hue, MainWindow};
use crate::style::*;
use crate::taskbar::settings::{Bunch, CornerStyle, Layer, Low, Near, OFFSET, SIZE, Shade, Share};
use crate::taskbar::visuals::corners::{Model, Nook};
use gpui::prelude::*;
use gpui::*;

const LARGE: Range = Range::new("corner_size", SIZE, 10, "px");
const ACROSS: Range = Range::new("across", OFFSET, 10, "px");
const DOWN: Range = Range::new("down", OFFSET, 10, "px");
const HUES: [Hue; 3] = [Hue::CornerFirst, Hue::CornerSecond, Hue::CornerThird];

impl MainWindow {
    pub fn corner_basics(&self, cx: &mut Context<Self>) -> Div {
        let is_on = self.settings.taskbar.corners.enabled;
        let toggle = |this: &mut Self, is_on, cx: &mut Context<Self>| this.toggle_corners(is_on, cx);
        rows()
            .child(self.switch_row("corners_on", is_on, toggle, cx))
            .child(muted(12.5).child(self.text("taskbar.corners_note")))
            .child(self.bunch_picker(cx))
    }

    pub fn corner_models(&self, cx: &mut Context<Self>) -> Div {
        let nook = self.bar.nook;
        let corner = *self.settings.taskbar.corners.of(nook);
        let open = move |this: &mut Self, is_on, cx: &mut Context<Self>| {
            this.change_held(|style: &mut CornerStyle| style.corners[nook as usize].is_on = is_on, cx);
        };
        let choose = move |this: &mut Self, variant, cx: &mut Context<Self>| {
            this.change_held(|style: &mut CornerStyle| style.corners[nook as usize].variant = variant, cx);
        };
        let name = format!("taskbar.model_variant.{}", corner.model.name());
        rows()
            .child(self.nook_picker(cx))
            .child(self.switch_row("corner_open", corner.is_on, open, cx))
            .child(self.model_picker(cx))
            .child(self.decor_variants(&name, corner.variant, choose, cx))
    }

    pub fn corner_colors(&self, cx: &mut Context<Self>) -> Div {
        self.decor_colors::<CornerStyle>(&self.settings.taskbar.corners.music, HUES, cx)
    }

    pub fn corner_motion(&self, cx: &mut Context<Self>) -> Div {
        let music = &self.settings.taskbar.corners.music;
        self.decor_motion(music, |style: &mut CornerStyle| &mut style.is_private, cx)
    }

    pub fn corner_places(&self, cx: &mut Context<Self>) -> Div {
        let style = &self.settings.taskbar.corners;
        let list = rows()
            .child(self.held_slider(&LARGE, |style: &mut CornerStyle| &mut style.size, cx))
            .child(self.held_slider(&ACROSS, |style: &mut CornerStyle| &mut style.across, cx))
            .child(self.held_slider(&DOWN, |style: &mut CornerStyle| &mut style.down, cx));
        if !self.bar.shows_more {
            return list;
        }
        let set_share = |style: &mut CornerStyle, wanted| style.share = wanted;
        let set_low = |style: &mut CornerStyle, wanted| style.low = wanted;
        let set_near = |style: &mut CornerStyle, wanted| style.near = wanted;
        let set_layer = |style: &mut CornerStyle, wanted| style.layer = wanted;
        let set_shade = |style: &mut CornerStyle, wanted| style.shade = wanted;
        list.child(self.held_choices("share", Share::ALL, Share::name, style.share, set_share, cx))
            .child(self.held_choices("low", Low::ALL, Low::name, style.low, set_low, cx))
            .child(self.held_choices("near", Near::ALL, Near::name, style.near, set_near, cx))
            .child(self.held_choices("layer", Layer::ALL, Layer::name, style.layer, set_layer, cx))
            .child(self.held_choices("shade", Shade::ALL, Shade::name, style.shade, set_shade, cx))
    }

    fn bunch_picker(&self, cx: &mut Context<Self>) -> Div {
        let used = self.settings.taskbar.corners.bunch();
        let bunches = Bunch::ALL.iter().map(|bunch| {
            let (bunch, text) = (*bunch, self.text(&format!("taskbar.bunch.{}", bunch.name())));
            Pick::new(text, used == Some(bunch), move |this, cx| {
                this.change_held(|style: &mut CornerStyle| style.corners = bunch.corners(), cx);
            })
        });
        let picker = self.picker("bunch", "taskbar.own_look", bunches.collect(), cx);
        aside(self.text("taskbar.bunch.title"), picker)
    }

    fn nook_picker(&self, cx: &mut Context<Self>) -> Div {
        let used = self.bar.nook;
        let nooks = Nook::ALL.iter().map(|nook| {
            let (nook, text) = (*nook, self.text(&format!("taskbar.nook.{}", nook.name())));
            Pick::new(text, used == nook, move |this, _| this.bar.nook = nook)
        });
        let picker = self.picker("nook", "taskbar.nook.title", nooks.collect(), cx);
        let copy = button("copy_corner", ButtonKind::Plain, None, self.text("taskbar.copy_to_all"))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.change_held(|style: &mut CornerStyle| style.copy_to_all(used), cx);
            }));
        aside(self.text("taskbar.nook.title"), copy).child(picker)
    }

    fn model_picker(&self, cx: &mut Context<Self>) -> Div {
        let nook = self.bar.nook;
        let corner = *self.settings.taskbar.corners.of(nook);
        let tiles = Model::ALL.iter().map(|model| {
            let (model, name) = (*model, model.name());
            let still = self.bar.decor_stills.borrow_mut().corner(model);
            let picture = div().relative().size(px(PICTURE[1])).child(still);
            let text = self.text(&format!("taskbar.model.{name}"));
            let choose = move |this: &mut Self, cx: &mut Context<Self>| {
                this.change_held(|style: &mut CornerStyle| style.choose_model(nook, model), cx);
            };
            let is_used = corner.is_on && corner.model == model;
            self.decor_tile(("model", model as usize), text, picture, is_used, choose, cx)
        });
        div().flex().flex_wrap().gap(px(9.)).children(tiles.collect::<Vec<_>>())
    }
}
