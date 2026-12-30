use gpui::prelude::*;
use gpui::*;
use super::*;

pub fn segments() -> Div {
    div()
        .flex()
        .h(px(29.))
        .rounded(corner_size(7.))
        .border_1()
        .border_color(rgb(tone(0x48494f)))
        .bg(faded(tone(0x1f2025), 0xa0))
}

pub fn segment(
    id: impl Into<ElementId>,
    icon: Option<Svg>,
    text: SharedString,
    chosen: bool,
    color: u32,
) -> Stateful<Div> {
    frame(id, &text, chosen)
        .when(chosen, |segment| lit(segment, color))
        .children(icon.map(|icon| icon.size(px(15.)).text_color(rgb(color))))
        .child(text)
}

pub fn sliding_segment(
    group: &'static str,
    id: impl Into<ElementId>,
    icon: Option<Svg>,
    text: SharedString,
    chosen: bool,
    color: u32,
) -> Stateful<Div> {
    let id = id.into();
    let mark = chosen.then(|| glide(group, id.clone(), lit(div(), color).rounded(corner_size(6.))));
    frame(id, &text, chosen)
        .children(mark)
        .children(icon.map(|icon| icon.size(px(15.)).text_color(rgb(color))))
        .child(text)
}

fn lit<E: Styled>(segment: E, color: u32) -> E {
    segment
        .border_1()
        .border_color(rgba((color << 8) | 0xc8))
        .bg(chosen_color(color))
        .shadow(glow(color, 0x28, 8.))
}

fn frame(id: impl Into<ElementId>, text: &SharedString, chosen: bool) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(text.clone())
        .tab_index(0)
        .flex()
        .flex_auto()
        .items_center()
        .justify_center()
        .gap(px(5.))
        .my(px(-1.))
        .mx(px(-1.))
        .px(px(8.))
        .rounded(corner_size(6.))
        .border_1()
        .border_color(transparent_black())
        .text_size(font_size(12.8))
        .text_color(rgb(if chosen { text_color() } else { muted_color() }))
        .whitespace_nowrap()
        .cursor_pointer()
        .hover(|style| style.text_color(rgb(text_color())))
        .focus_visible(|style| style.border_color(rgb(text_color())))
}
