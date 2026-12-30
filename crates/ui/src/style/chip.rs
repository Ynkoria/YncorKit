use gpui::prelude::*;
use gpui::*;
use super::*;

pub fn chip(id: impl Into<ElementId>, text: SharedString, chosen: bool) -> Stateful<Div> {
    shaped(segment(id, None, text, chosen, highlight_color())).when(!chosen, resting)
}

pub fn sliding_chip(
    group: &'static str,
    id: impl Into<ElementId>,
    text: SharedString,
    chosen: bool,
) -> Stateful<Div> {
    resting(shaped(sliding_segment(group, id, None, text, chosen, highlight_color())))
}

fn shaped(chip: Stateful<Div>) -> Stateful<Div> {
    chip.flex_none().m_0().h(px(28.)).px(px(11.))
}

fn resting(chip: Stateful<Div>) -> Stateful<Div> {
    chip.border_color(rgb(tone(0x48494f))).bg(faded(tone(0x1f2025), 0xa0))
}

pub fn missing_chip(text: SharedString) -> Div {
    div()
        .flex()
        .items_center()
        .h(px(28.))
        .px(px(11.))
        .rounded(corner_size(6.))
        .border_1()
        .border_dashed()
        .border_color(line_color())
        .text_size(font_size(12.8))
        .text_color(faded(muted_color(), 0x80))
        .child(text)
}
