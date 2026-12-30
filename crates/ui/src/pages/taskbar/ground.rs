use super::cards::{card, info, labelled};
use super::looks::{DIM, GLOW, OPACITY};
use super::picks::Pick;
use super::rows::{Range, chips, rows};
use crate::main_window::{Hue, MainWindow};
use crate::style::*;
use crate::taskbar::settings::{BarStyle, ColorStyle, Fill};
use gpui::prelude::*;
use gpui::*;

const LABEL: f32 = 172.;
const SHORT: f32 = 92.;
const SWATCHES: [u32; 8] = [0xf4f4f6, 0x4a48c8, 0x2fb8d8, 0xe5484d, 0xf0912c, 0x4fbf6a, 0x7a4fd8, 0xe0529c];

impl MainWindow {
    pub fn ground_card(&self, cx: &mut Context<Self>) -> Div {
        let color = &self.settings.taskbar.style.color;
        let slide = |name: &str, range: &Range, value: fn(&mut BarStyle) -> &mut u32, cx: &mut Context<Self>| {
            labelled(LABEL, self.text(name), self.held_slide(range, value, cx))
        };
        let mut content = rows().gap(px(8.)).child(labelled(SHORT, self.text("taskbar.look.ground"), self.ground_strip(cx)));
        let dim: fn(&mut BarStyle) -> &mut u32 = |style| &mut style.color.dim;
        content = match color.fill {
            Fill::Ambience => content
                .child(slide("taskbar.look.glow", &GLOW, |style| &mut style.color.glow, cx))
                .child(slide("taskbar.look.dim", &DIM, dim, cx)),
            Fill::Soft => content.child(slide("taskbar.look.dim", &DIM, dim, cx)),
            Fill::Solid | Fill::Gradient | Fill::Glass => {
                let mut hues = vec![self.hue_button(Hue::First, "first_color", cx)];
                if color.fill == Fill::Gradient {
                    hues.push(self.hue_button(Hue::Second, "second_color", cx));
                }
                content
                    .child(labelled(LABEL, self.text("taskbar.colors"), chips().children(hues)))
                    .children(self.hue_card(&[Hue::First, Hue::Second], cx))
                    .child(slide("taskbar.opacity", &OPACITY, |style| &mut style.color.opacity, cx))
            }
            Fill::Clear | Fill::Theme | Fill::Windows => content,
        };
        let note = if color.fill == Fill::Ambience {
            self.text("taskbar.look.ambience_note")
        } else {
            self.text(&format!("taskbar.fill.{}_hint", color.fill.name()))
        };
        let swatches = (color.fill == Fill::Ambience).then(|| {
            let swatches = SWATCHES.map(|color| div().w(px(14.)).h_full().bg(rgb(color)));
            div().flex().flex_shrink_0().h(px(15.)).overflow_hidden().rounded(px(3.)).children(swatches)
        });
        let content = content.child(div().flex_1()).child(info(note).children(swatches));
        card(icon!("palette"), self.text("taskbar.look.look"), content)
    }

    fn ground_strip(&self, cx: &mut Context<Self>) -> Div {
        let color = &self.settings.taskbar.style.color;
        let set = |change: fn(&mut ColorStyle)| {
            move |this: &mut Self, cx: &mut Context<Self>| this.change_style(|style| change(&mut style.color), cx)
        };
        let (fill, is_matte) = (color.fill, color.is_matte());
        let is_own = matches!(fill, Fill::Solid | Fill::Gradient | Fill::Glass) && !is_matte;
        let live = self.text("taskbar.look.ambience");
        let live = if fill == Fill::Ambience { format!("{live} ★").into() } else { live };
        let mut picks = vec![
            Pick::new(live, fill == Fill::Ambience, set(|color| color.fill = Fill::Ambience)),
            Pick::new(self.text("taskbar.fill.clear"), fill == Fill::Clear, set(|color| color.fill = Fill::Clear)),
            Pick::new(self.text("taskbar.look.matte"), is_matte, set(ColorStyle::make_matte)),
            Pick::new(self.text("taskbar.look.color"), is_own, set(ColorStyle::make_own)),
        ];
        if matches!(fill, Fill::Windows | Fill::Theme | Fill::Soft) {
            let text = self.text(&format!("taskbar.fill.{}", fill.name()));
            picks.insert(0, Pick::new(text, true, |_, _| ()));
        }
        self.strip("ground", picks, false, cx)
    }
}
