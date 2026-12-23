use crate::style::*;
use gpui::*;

pub const DIM: u32 = 0x00000073;

pub fn around(chosen: Bounds<Pixels>) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let mut chosen = chosen;
            chosen.origin += bounds.origin;
            let sides = [
                Bounds::from_corners(bounds.origin, point(bounds.right(), chosen.top())),
                Bounds::from_corners(point(bounds.left(), chosen.bottom()), bounds.bottom_right()),
                Bounds::from_corners(point(bounds.left(), chosen.top()), chosen.bottom_left()),
                Bounds::from_corners(chosen.top_right(), point(bounds.right(), chosen.bottom())),
            ];
            for side in sides {
                window.paint_quad(fill(side, rgba(DIM)));
            }
            window.paint_quad(outline(chosen.dilate(px(2.)), rgb(highlight_color()), BorderStyle::Solid));
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}
