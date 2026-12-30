use crate::style::*;
use gpui::prelude::*;
use gpui::*;

const NARROWEST: f32 = 430.;
const HEADING: f32 = 38.;

pub fn section_title(text: SharedString) -> Div {
    title(16., text).flex_shrink_0().pt(px(4.))
}

pub fn pair(left: Div, right: Div) -> Div {
    let half = |card: Div| card.flex_1().min_w(px(NARROWEST));
    div().flex().flex_shrink_0().flex_wrap().gap(px(14.)).child(half(left)).child(half(right))
}

pub fn card_heading(icon: Svg, text: SharedString) -> Div {
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(9.))
        .h(px(HEADING))
        .child(icon.size(px(17.)).flex_shrink_0().text_color(rgb(highlight_color())))
        .child(title(14.5, text))
}

pub fn card(icon: Svg, text: SharedString, content: Div) -> Div {
    panel()
        .flex()
        .flex_col()
        .px(px(16.))
        .pb(px(14.))
        .child(card_heading(icon, text))
        .child(content.flex_1())
}

pub fn labelled(width: f32, label: SharedString, content: impl IntoElement) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(12.))
        .child(div().w(px(width)).flex_shrink_0().text_size(font_size(13.2)).child(label))
        .child(div().flex().flex_col().flex_1().min_w_0().child(content))
}

pub fn small_chip(id: impl Into<ElementId>, text: SharedString, is_used: bool) -> Stateful<Div> {
    chip(id, text, is_used).h(px(20.)).px(px(8.)).text_size(font_size(11.5)).rounded(corner_size(11.))
}

pub fn info(text: SharedString) -> Div {
    let color = highlight_color();
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(14.))
        .px(px(12.))
        .py(px(11.))
        .rounded(corner_size(8.))
        .border_1()
        .border_color(faded(color, 0x40))
        .bg(faded(color, 0x0d))
        .child(muted(12.5).flex_1().min_w_0().child(text))
}
