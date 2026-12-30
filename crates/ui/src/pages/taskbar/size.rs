use super::cards::{card, labelled, small_chip};
use super::picks::Pick;
use super::rows::{Range, rows};
use crate::main_window::MainWindow;
use crate::style::*;
use crate::taskbar::settings::{BarStyle, ICONS, Ready, Side, THICKNESS};
use gpui::prelude::*;
use gpui::*;

const LABEL: f32 = 116.;
const HEIGHT: Range = Range::new("thickness", THICKNESS, 1, "px");
const ICON: Range = Range::new("icons", ICONS, 1, "px");
const HEIGHTS: [(&str, u32); 3] = [("thin", 36), ("normal", 48), ("thick", 58)];
const SIDES: [(&str, u32); 3] = [("small", 18), ("medium", 24), ("large", 32)];
const LOOKS: [(&str, Ready); 3] = [("plain", Ready::Plain), ("classic", Ready::Windows), ("modern", Ready::Dock)];

impl MainWindow {
    pub fn size_card(&self, cx: &mut Context<Self>) -> Div {
        let used = &self.settings.taskbar.style;
        let height = self.held_slide(&HEIGHT, |style: &mut BarStyle| &mut style.shape.thickness, cx);
        let icon = self.held_slide(&ICON, |style: &mut BarStyle| &mut style.shape.icon_size, cx);
        let heights = HEIGHTS.map(|(name, size)| {
            let text = self.text(&format!("taskbar.look.{name}")).replace("{size}", &size.to_string());
            small_chip(("height", size as usize), text.into(), used.shape.thickness == size).on_click(cx.listener(
                move |this, _, _, cx| this.change_style(|style| style.shape.thickness = size, cx),
            ))
        });
        let sides = SIDES.map(|(name, size)| {
            let text = self.text(&format!("taskbar.look.{name}"));
            small_chip(("side", size as usize), text, used.shape.icon_size == size).on_click(cx.listener(
                move |this, _, _, cx| this.change_style(|style| style.shape.icon_size = size, cx),
            ))
        });
        let chips = |chips: [Stateful<Div>; 3]| div().flex().flex_wrap().gap(px(7.)).pt(px(1.)).children(chips);
        let stacked = |slide: Div, below: Div| div().flex().flex_col().child(slide).child(below);
        let align = Side::ALL.iter().map(|side| {
            let side = *side;
            let text = self.text(&format!("taskbar.side.{}", side.name()));
            Pick::new(text, used.gathered() == side, move |this, cx| this.change_style(|style| style.gather(side), cx))
        });
        let align = self.strip("align", align.collect(), true, cx);
        let content = rows()
            .gap(px(8.))
            .child(labelled(LABEL, self.text("taskbar.look.ready"), self.look_strip(cx)))
            .child(labelled(LABEL, self.text("taskbar.thickness"), stacked(height, chips(heights))).items_start())
            .child(labelled(LABEL, self.text("taskbar.icons"), stacked(icon, chips(sides))).items_start())
            .child(labelled(LABEL, self.text("taskbar.look.align"), align));
        card(icon!("ruler"), self.text("taskbar.look.place"), content)
    }

    fn look_strip(&self, cx: &mut Context<Self>) -> Div {
        let used = &self.settings.taskbar.style;
        let known = LOOKS.iter().find(|(_, ready)| ready.style() == *used);
        let other = Ready::ALL.iter().find(|ready| known.is_none() && ready.style() == *used);
        let own = match other {
            Some(ready) => self.text(&format!("taskbar.ready.{}", ready.name())),
            None => self.text("taskbar.look.own"),
        };
        let own = Pick::new(own, known.is_none(), |this, cx| this.own_look(cx));
        let looks = LOOKS.iter().map(|(name, ready)| {
            let (ready, text) = (*ready, self.text(&format!("taskbar.look.{name}")));
            let is_used = known.is_some_and(|(_, known)| *known == ready);
            Pick::new(text, is_used, move |this, cx| this.try_look(ready, cx))
        });
        self.strip("ready_look", std::iter::once(own).chain(looks).collect(), true, cx)
    }
}
