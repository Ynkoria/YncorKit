use super::wallpaper::{tone_at, wallpaper};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;

pub const AWAY: f32 = 10.;
const STAND: [f32; 2] = [112., 12.];
const MONITOR: f32 = 0.58;

pub fn label(text: SharedString, has_dot: bool) -> Div {
    let color = highlight_color();
    let dot = has_dot.then(|| div().size(px(6.)).rounded_full().bg(rgb(color)).shadow(glow(color, 0xb0, 7.)));
    div()
        .absolute()
        .flex()
        .items_center()
        .gap(px(7.))
        .h(px(24.))
        .px(px(9.))
        .rounded(corner_size(6.))
        .border_1()
        .border_color(line_color())
        .bg(faded(tone(0x1d1d22), 0xd8))
        .text_size(font_size(11.8))
        .text_color(rgb(text_color()))
        .children(dot)
        .child(text)
}

pub fn monitor(is_top: bool, space: f32) -> Div {
    let away = space + STAND[1];
    let shine = |color: u32| {
        let shine = BoxShadow::new(px(0.), px(0.), faded(color, 0x8c).into()).blur_radius(px(46.)).spread_radius(px(8.));
        div().flex_1().h_full().shadow(vec![shine])
    };
    let lights = div().absolute().inset_0().flex().child(shine(tone_at(0.1))).child(shine(tone_at(0.9)));
    let screen = div().absolute().left(px(7.)).right(px(7.)).overflow_hidden().child(wallpaper());
    let frame = div().absolute().inset_0().bg(rgb(0x17171b)).border_color(rgb(0x3a3a41)).border_x_1();
    let frame = if is_top {
        frame.rounded_t(px(9.)).border_t_1().child(screen.top(px(7.)).bottom_0())
    } else {
        frame.rounded_b(px(9.)).border_b_1().child(screen.top_0().bottom(px(7.)))
    };
    let shown = div().absolute().left(relative((1. - MONITOR) / 2.)).w(relative(MONITOR));
    let shown = if is_top { shown.top(px(away)).bottom_0() } else { shown.top_0().bottom(px(away)) };
    let stand = div().absolute().left_0().right_0().flex().justify_center().h(px(STAND[1]));
    let stand = if is_top { stand.top(px(space)) } else { stand.bottom(px(space)) };
    let stand = stand.child(div().w(px(STAND[0])).h_full().bg(blend(180., rgb(0x0d0d10), rgb(0x1e1e23))));
    div().absolute().inset_0().child(shown.child(lights).child(frame)).child(stand)
}

pub fn player(is_top: bool, space: f32, is_free: bool) -> Div {
    let sign = |icon: Svg, side: f32, alpha: u32| icon.size(px(side)).flex_shrink_0().text_color(rgba(0xffffff00 | alpha));
    let signs = div()
        .flex()
        .items_center()
        .justify_between()
        .child(sign(icon!("shuffle"), 10., 0x90))
        .child(sign(icon!("previous"), 12., 0xf0))
        .child(sign(icon!("play"), 13., 0xff))
        .child(sign(icon!("next"), 12., 0xf0))
        .child(sign(icon!("repeat"), 10., 0x90));
    let line = div().relative().h(px(2.)).rounded_full().bg(rgba(0xffffff30));
    let line = line.child(div().h_full().w(relative(0.42)).rounded_full().bg(rgb(0xf0c987)));
    let shown = div()
        .absolute()
        .right(relative((1. - MONITOR) / 2. + 0.016))
        .flex()
        .flex_col()
        .gap(px(7.))
        .w(px(122.))
        .px(px(9.))
        .py(px(8.))
        .rounded(px(6.))
        .bg(rgba(0x17141ed0))
        .child(line)
        .child(signs);
    let away = px(space + if is_free { AWAY } else { STAND[1] + 15. });
    if is_top { shown.top(away) } else { shown.bottom(away) }
}
