use gpui::prelude::*;
use gpui::*;
use super::*;

pub fn history_chart(parts: Vec<f32>, places: usize, color: u32) -> Div {
    let bars = canvas(
        |_, _, _| (),
        move |bounds, (), window, _| paint_bars(&parts, places, color, bounds, window),
    );
    div()
        .overflow_hidden()
        .rounded(corner_size(8.))
        .border_1()
        .border_color(line_color())
        .bg(shade(0x08))
        .p(px(5.))
        .child(bars.size_full())
}

fn paint_bars(
    parts: &[f32],
    places: usize,
    color: u32,
    bounds: Bounds<Pixels>,
    window: &mut Window,
) {
    let (width, height) = (bounds.size.width, bounds.size.height);
    for quarter in 0..4 {
        let corner = bounds.origin + point(px(0.), height * (quarter as f32 / 4.));
        window.paint_quad(fill(Bounds::new(corner, size(width, px(1.))), shade(0x0c)));
    }
    let step = width / places.max(1) as f32;
    let first = places.saturating_sub(parts.len());
    for (index, part) in parts.iter().rev().take(places).rev().enumerate() {
        let tall = (height * part.clamp(0., 1.)).max(px(2.));
        let corner = bounds.origin + point(step * (first + index) as f32, height - tall);
        let bar = Bounds::new(corner, size((step - px(1.5)).max(px(1.)), tall));
        window.paint_quad(fill(bar, blend(180., faded(color, 0xf0), faded(color, 0x60))));
    }
}

pub fn meter(part: f32, color: u32) -> Div {
    let used = blend(90., faded(color, 0xa0), rgb(color));
    div()
        .w_full()
        .flex_shrink_0()
        .h(px(6.))
        .rounded_full()
        .bg(rgb(tone(0x37373b)))
        .child(div().h_full().w(relative(part.clamp(0., 1.))).rounded_full().bg(used))
}
