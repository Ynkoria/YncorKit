use gpui::prelude::*;
use gpui::*;
use super::*;

#[derive(Clone, Copy, PartialEq)]
pub enum ButtonKind {
    Plain,
    Accent,
    Primary,
}

pub fn button(
    id: impl Into<ElementId>,
    kind: ButtonKind,
    icon: Option<Svg>,
    text: SharedString,
) -> Stateful<Div> {
    let icon_color = Palette::choose(kind).text;
    base_button(id, kind, text.clone())
        .gap_2()
        .px(px(12.))
        .children(icon.map(|icon| icon.size(px(17.)).text_color(icon_color)))
        .child(text)
}

pub fn icon_button(id: impl Into<ElementId>, icon: Svg, name: SharedString) -> Stateful<Div> {
    base_button(id, ButtonKind::Plain, name)
        .px(px(8.))
        .child(icon.size(px(17.)).text_color(Palette::choose(ButtonKind::Plain).text))
}

struct Palette {
    fill: Background,
    hovered: Background,
    pressed: Background,
    border: Hsla,
    focus: Hsla,
    text: Hsla,
}

impl Palette {
    fn choose(kind: ButtonKind) -> Self {
        match kind {
            ButtonKind::Accent => Self {
                fill: rgba((accent_color() << 8) | 0x80).into(),
                hovered: rgba((accent_color() << 8) | 0xb0).into(),
                pressed: rgba((accent_color() << 8) | 0x60).into(),
                border: rgba((highlight_color() << 8) | 0xb0).into(),
                focus: rgb(text_color()).into(),
                text: rgb(on_accent()).into(),
            },
            ButtonKind::Primary => Self {
                fill: blend(90., rgb(primary(0xd0978c, 0.12)), rgb(primary(0xe6b2a7, 0.))),
                hovered: rgb(mix(highlight_color(), 0xffffff, 0.18)).into(),
                pressed: rgb(primary(0xc08474, 0.2)).into(),
                border: rgb(mix(highlight_color(), 0xffffff, 0.3)).into(),
                focus: rgb(text_color()).into(),
                text: rgb(on_highlight()).into(),
            },
            ButtonKind::Plain => Self {
                fill: rgb(tone(0x33353b)).into(),
                hovered: rgb(tone(0x43454c)).into(),
                pressed: rgb(tone(0x4d4f57)).into(),
                border: rgb(tone(0x505157)).into(),
                focus: rgb(highlight_color()).into(),
                text: rgb(text_color()).into(),
            },
        }
    }
}

fn primary(designed: u32, darker: f32) -> u32 {
    let color = tinted(designed);
    if color == designed { color } else { mix(color, 0x000000, darker) }
}

fn base_button(id: impl Into<ElementId>, kind: ButtonKind, name: SharedString) -> Stateful<Div> {
    let color = Palette::choose(kind);
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(name)
        .tab_index(0)
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .h(px(32.))
        .rounded(corner_size(8.))
        .border_1()
        .border_color(color.border)
        .bg(color.fill)
        .text_size(font_size(13.5))
        .text_color(color.text)
        .font_weight(if kind == ButtonKind::Plain {
            FontWeight::NORMAL
        } else {
            FontWeight::MEDIUM
        })
        .when(kind == ButtonKind::Primary, |button| button.shadow(glow(glow_color(), 0x70, 14.)))
        .cursor_pointer()
        .hover(move |style| style.bg(color.hovered))
        .active(move |style| style.bg(color.pressed))
        .focus_visible(move |style| style.border_color(color.focus))
}
