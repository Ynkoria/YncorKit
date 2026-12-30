use gpui::prelude::*;
use gpui::*;
use super::*;

pub const DROP: [f32; 2] = [0., -7.];
pub const RISE: [f32; 2] = [0., 7.];

pub fn drop_card(id: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .absolute()
        .p(px(5.))
        .occlude()
        .rounded(corner_size(8.))
        .border_1()
        .border_color(rgb(tone(0x5a5b61)))
        .bg(rgb(tone(0x2d2e33)))
        .shadow_lg()
}

pub fn page_heading(text: SharedString, details: SharedString, buttons: Div) -> Div {
    let color = highlight_color();
    let dot = div()
        .mt(px(4.))
        .size(px(7.))
        .flex_shrink_0()
        .rounded_full()
        .bg(rgb(color))
        .shadow(glow(glow_color(), 0xb0, 9.));
    let texts = div()
        .flex()
        .flex_col()
        .min_w_0()
        .gap(px(5.))
        .child(div().flex().items_center().gap(px(10.)).child(title(24., text)).child(dot))
        .child(muted(13.).child(details));
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_between()
        .gap(px(16.))
        .child(texts)
        .child(buttons.flex().flex_shrink_0().items_center().gap(px(9.)))
}

pub fn icon_tile(icon: Svg, size: f32) -> Div {
    let color = highlight_color();
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .size(px(size))
        .rounded(corner_size(10.))
        .border_1()
        .border_color(faded(color, 0x50))
        .bg(blend(150., faded(color, 0x38), faded(color, 0x10)))
        .child(icon.size(px(size * 0.52)).text_color(rgb(color)))
}

pub fn filter_bar(chips: impl IntoIterator<Item = AnyElement>, choices: Div) -> Div {
    let chips = div().flex().flex_1().flex_wrap().min_w_0().items_center().gap(px(8.)).children(chips);
    panel()
        .flex()
        .flex_shrink_0()
        .items_start()
        .gap(px(12.))
        .px(px(12.))
        .py(px(10.))
        .child(chips)
        .child(choices.flex().flex_shrink_0().items_center().gap(px(8.)))
}

pub fn drop_list(opener: Stateful<Div>, list: Option<Stateful<Div>>) -> Div {
    let list = list.map(|list| {
        let list = list.top(px(36.)).right_0().min_w(px(190.));
        deferred(arrive("list", DROP, list)).with_priority(1)
    });
    div().relative().flex_shrink_0().child(opener).children(list)
}
