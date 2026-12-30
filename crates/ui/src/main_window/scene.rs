use crate::style::*;
use gpui::*;

pub const MENU_WIDTH: f32 = 196.;
pub const TITLE_HEIGHT: f32 = 37.;
pub const HEADER_HEIGHT: f32 = 73.;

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
