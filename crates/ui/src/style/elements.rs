use gpui::prelude::*;
use gpui::*;
use super::*;

pub fn panel() -> Div {
    div()
        .rounded(corner_size(14.))
        .border_1()
        .border_color(rgb(tone(0x47474d)))
        .bg(panel_color())
}

pub fn badge(color: u32, icon: Option<Svg>, text: SharedString) -> Div {
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(6.))
        .h(px(24.))
        .px(px(10.))
        .rounded_full()
        .border_1()
        .border_color(rgba((color << 8) | 0x66))
        .bg(rgba((color << 8) | 0x1f))
        .text_size(font_size(12.))
        .text_color(rgb(color))
        .children(icon.map(|icon| icon.size(px(14.)).text_color(rgb(color))))
        .child(text)
}

pub fn muted(size: f32) -> Div {
    div().text_size(font_size(size)).text_color(rgb(muted_color()))
}

pub fn title(size: f32, text: SharedString) -> Div {
    div()
        .text_size(font_size(size))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text)
}

pub fn link(id: &'static str, text: SharedString) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(text.clone())
        .tab_index(0)
        .text_size(font_size(12.5))
        .text_color(rgb(muted_color()))
        .underline()
        .cursor_pointer()
        .hover(|style| style.text_color(rgb(text_color())))
        .focus_visible(|style| style.text_color(rgb(accent_color())))
        .child(text)
}

pub fn checkbox(id: impl Into<ElementId>, checked: bool, text: SharedString) -> Stateful<Div> {
    let mark = div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .size(px(18.))
        .rounded(corner_size(4.))
        .border_1()
        .border_color(rgb(if checked { accent_color() } else { muted_color() }))
        .when(checked, |mark| {
            mark.bg(rgb(accent_fill()))
                .child(icon!("check").size(px(14.)).text_color(rgb(on_accent())))
        });
    div()
        .id(id)
        .role(Role::CheckBox)
        .aria_label(text.clone())
        .aria_toggled(if checked { Toggled::True } else { Toggled::False })
        .tab_index(0)
        .flex()
        .items_center()
        .gap(px(10.))
        .p(px(6.))
        .rounded(corner_size(6.))
        .border_1()
        .border_color(transparent_black())
        .cursor_pointer()
        .focus_visible(|style| style.border_color(rgb(accent_color())))
        .child(mark)
        .child(div().min_w_0().truncate().child(text))
}

pub fn switch(id: impl Into<ElementId>, is_on: bool, text: SharedString) -> Stateful<Div> {
    let color = highlight_color();
    let knob = div().rounded_full().bg(white());
    let track = if is_on { rgb(color) } else { rgb(tone(0x4a494e)) };
    div()
        .id(id)
        .role(Role::Switch)
        .aria_label(text)
        .aria_toggled(if is_on { Toggled::True } else { Toggled::False })
        .tab_index(0)
        .flex()
        .flex_shrink_0()
        .items_center()
        .when(is_on, |track| track.justify_end().shadow(glow(color, 0x38, 8.)))
        .w(px(35.))
        .h(px(19.))
        .px(px(2.))
        .rounded_full()
        .border_1()
        .border_color(transparent_black())
        .bg(track)
        .cursor_pointer()
        .focus_visible(|style| style.border_color(rgb(text_color())))
        .child(div().size(px(14.)).child(glide_alone(usize::from(is_on), knob)))
}

pub fn list_row(first: bool) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(12.))
        .min_h(px(62.))
        .px(px(18.))
        .py(px(9.))
        .when(!first, |row| row.border_t_1().border_color(line_color()))
}
