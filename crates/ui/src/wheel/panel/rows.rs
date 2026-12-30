use crate::style::*;
use gpui::prelude::*;
use gpui::*;

pub fn card() -> Div {
    div()
        .flex()
        .flex_col()
        .rounded(corner_size(10.))
        .border_1()
        .border_color(line_color())
        .bg(faded(surface_color(), 0xf0))
}

pub fn faint(size: f32) -> Div {
    div().text_size(font_size(size)).text_color(rgb(muted_color()))
}

pub fn heading(text: SharedString, description: Option<SharedString>) -> Div {
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(10.))
        .min_h(px(60.))
        .px(px(16.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(title(15.5, text).truncate())
                .children(description.map(|text| faint(12.).truncate().child(text))),
        )
}

pub fn line() -> Div {
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(11.))
        .h(px(50.))
        .mx(px(12.))
        .mb(px(7.))
        .px(px(12.))
        .rounded(corner_size(8.))
        .border_1()
        .border_color(shade(0x1c))
        .bg(shade(0x0d))
}

pub fn row(icon: Svg, accent: u32, text: SharedString, description: SharedString) -> Div {
    line()
        .child(icon.flex_shrink_0().size(px(19.)).text_color(rgb(accent)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(title(13.5, text).truncate())
                .child(faint(12.).truncate().child(description)),
        )
}

pub fn tiles() -> Div {
    div().flex().flex_shrink_0().gap(px(8.)).px(px(12.)).pb(px(7.))
}

pub fn tile() -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .flex_basis(px(0.))
        .min_w_0()
        .p(px(12.))
        .rounded(corner_size(8.))
        .border_1()
        .border_color(shade(0x1c))
        .bg(shade(0x0d))
}

pub fn measured(icon: Svg, color: u32, name: SharedString, details: SharedString, part: f32) -> Div {
    let texts = div()
        .flex()
        .justify_between()
        .gap(px(10.))
        .child(title(13.5, name).truncate())
        .child(faint(12.5).flex_shrink_0().child(details));
    line().child(icon.flex_shrink_0().size(px(19.)).text_color(rgb(color))).child(
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(px(5.))
            .child(texts)
            .child(meter(part, color)),
    )
}

pub fn small_button(id: impl Into<ElementId>, icon: Svg, name: SharedString) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(name)
        .tab_index(0)
        .flex_shrink_0()
        .p(px(6.))
        .rounded(corner_size(6.))
        .cursor_pointer()
        .hover(|style| style.bg(shade(0x24)))
        .focus_visible(|style| style.bg(shade(0x24)))
        .child(icon.size(px(11.)).text_color(rgb(muted_color())))
}

pub fn note(text: SharedString) -> Div {
    faint(12.5).px(px(16.)).pb(px(14.)).child(text)
}
