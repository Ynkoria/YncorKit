use crate::style::{blend, disc, mix};
use gpui::prelude::*;
use gpui::*;

const STOPS: [(f32, u32); 7] = [
    (0., 0x24469c),
    (0.2, 0x2f86a4),
    (0.4, 0xa9c58a),
    (0.54, 0xf6cf76),
    (0.68, 0xef8a3e),
    (0.84, 0xb8405e),
    (1., 0x6b2c7c),
];
const SUN: [u32; 2] = [0xfbe9b2, 0xf5cb6c];

pub fn tone_at(place: f32) -> u32 {
    let pairs = STOPS.windows(2).map(|pair| (pair[0], pair[1]));
    for ((from, first), (to, last)) in pairs {
        if place <= to {
            return mix(first, last, (place - from) / (to - from));
        }
    }
    STOPS[STOPS.len() - 1].1
}

pub fn wallpaper() -> Div {
    let parts = STOPS.windows(2).map(|pair| {
        let ((from, first), (to, last)) = (pair[0], pair[1]);
        div().h_full().flex_shrink_0().w(relative(to - from)).bg(blend(90., rgb(first), rgb(last)))
    });
    let sun = canvas(
        |_, _, _| (),
        |area, (), window, _| {
            let radius = f32::from(area.size.width) * 0.24;
            let low = f32::from(area.size.height) * 0.42;
            let center = point(area.center().x, area.top() + px(low - radius));
            disc(center, radius, blend(180., rgb(SUN[0]), rgb(SUN[1])), window);
        },
    );
    div()
        .absolute()
        .inset_0()
        .overflow_hidden()
        .flex()
        .children(parts)
        .child(sun.absolute().inset_0().size_full())
}

#[cfg(test)]
mod tests {
    use super::{STOPS, tone_at};

    #[test]
    fn the_colors_flow_from_one_end_to_the_other() {
        assert_eq!((tone_at(0.), tone_at(1.)), (STOPS[0].1, STOPS[6].1));
        assert_eq!(tone_at(0.54), STOPS[3].1);
        assert_ne!(tone_at(0.1), tone_at(0.15));
    }
}
