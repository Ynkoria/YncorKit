use gpui::prelude::*;
use gpui::*;
use std::rc::Rc;
use super::*;

pub fn slider(
    id: impl Into<ElementId>,
    name: SharedString,
    steps: usize,
    value: usize,
    color: u32,
    on_change: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let on_change = Rc::new(on_change);
    let change_by_key = on_change.clone();
    let place = |step: usize| relative((step as f32 + 0.5) / steps as f32);
    let id = id.into();
    let grip = held(id.clone(), move |at, window, cx| {
        let step = step_at(at.x, steps);
        if step != value {
            on_change(&step, window, cx);
        }
    });
    let used = linear_gradient(
        90.,
        linear_color_stop(rgba((color << 8) | 0xa0), 0.),
        linear_color_stop(rgb(color), 1.),
    );
    div()
        .id(id)
        .role(Role::Slider)
        .aria_label(name)
        .tab_index(0)
        .relative()
        .flex()
        .h(px(18.))
        .rounded(corner_size(6.))
        .cursor_pointer()
        .focus_visible(|style| style.bg(rgba((text_color() << 8) | 0x18)))
        .on_key_down(move |event, window, cx| {
            let step = match event.keystroke.key.as_str() {
                "left" | "down" => value.saturating_sub(1),
                "right" | "up" => (value + 1).min(steps - 1),
                _ => return,
            };
            change_by_key(&step, window, cx);
        })
        .child(line().right_0().border_1().border_color(rgb(tone(0x4d4d52))).bg(rgb(tone(0x37373b))))
        .child(line().w(place(value)).bg(used).shadow(glow(color, 0x38, 5.)))
        .child(
            div()
                .absolute()
                .left(place(value))
                .top(px(2.))
                .ml(px(-7.))
                .size(px(14.))
                .rounded_full()
                .border_1()
                .border_color(rgba(0xffffff70))
                .bg(rgb(color))
                .shadow(glow(color, 0x60, 8.)),
        )
        .child(grip)
}

fn step_at(place: f32, steps: usize) -> usize {
    ((place * steps as f32) as usize).min(steps.saturating_sub(1))
}

fn line() -> Div {
    div().absolute().left_0().top(px(6.5)).h(px(5.)).rounded_full()
}

#[cfg(test)]
mod tests {
    use super::step_at;

    #[test]
    fn the_whole_line_leads_to_every_step() {
        assert_eq!([0., 0.24, 0.26, 0.99, 1.].map(|place| step_at(place, 4)), [0, 0, 1, 3, 3]);
        assert_eq!(step_at(1., 1), 0);
    }
}
