use crate::style::*;
use gpui::*;

pub const MENU_WIDTH: f32 = 205.;
pub const TITLE_HEIGHT: f32 = 37.;
pub const HEADER_HEIGHT: f32 = 73.;

const NARROW: f32 = 171.;
const WIDE: f32 = 204.;
const BACK: f32 = 218.;
const MIDDLE: f32 = 0.45;

pub fn warm_light() -> Div {
    div()
        .absolute()
        .top(px(TITLE_HEIGHT + 10.))
        .left(relative(0.5))
        .ml(px(-190.))
        .w(px(380.))
        .h(px(150.))
        .rounded_full()
        .shadow(glow(glowing(0xb0665c), 0xc8, 130.))
}

pub fn menu_background() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |bounds, _, window, _| {
            let at = |x: f32, part: f32| bounds.origin + point(px(x), bounds.size.height * part);
            let upper = |path: &mut PathBuilder| {
                path.curve_to(at(WIDE, MIDDLE), at(WIDE - 3., MIDDLE / 2.));
            };
            let lower = |path: &mut PathBuilder| {
                path.curve_to(at(NARROW, 1.), at(WIDE - 1., 0.72));
            };
            for (edge, end) in [(0., 0.18), (1., 0.82)] {
                let mut back = PathBuilder::fill();
                back.move_to(at(NARROW - 20., edge));
                back.line_to(at(BACK, edge));
                back.curve_to(at(WIDE - 13., end), at(WIDE - 2., (edge + end) / 2.));
                back.line_to(at(NARROW - 20., end));
                back.close();
                if let Ok(back) = back.build() {
                    window.paint_path(back, rgb(tone(0x202126)));
                }
                let mut line = PathBuilder::stroke(px(1.));
                line.move_to(at(BACK, edge));
                line.curve_to(at(WIDE - 13., end), at(WIDE - 2., (edge + end) / 2.));
                if let Ok(line) = line.build() {
                    window.paint_path(line, rgb(tone(0x3a3b40)));
                }
            }
            let mut area = PathBuilder::fill();
            area.move_to(at(0., 0.));
            area.line_to(at(NARROW, 0.));
            upper(&mut area);
            lower(&mut area);
            area.line_to(at(0., 1.));
            area.close();
            if let Ok(area) = area.build() {
                window.paint_path(area, menu_color());
            }
            let mut edge = PathBuilder::stroke(px(1.2));
            edge.move_to(at(NARROW, 0.));
            upper(&mut edge);
            lower(&mut edge);
            if let Ok(edge) = edge.build() {
                window.paint_path(edge, rgb(tone(0x55545a)));
            }
            paint_glow(window, glow_color(), Fade::Above, |path| {
                path.move_to(at(NARROW, 0.));
                upper(path);
            });
            paint_glow(window, glow_color(), Fade::Below, |path| {
                path.move_to(at(WIDE, MIDDLE));
                lower(path);
            });
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}
