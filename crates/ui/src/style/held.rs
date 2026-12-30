use gpui::*;
use std::cell::RefCell;

type Place = Point<f32>;

thread_local! {
    static HELD: RefCell<Option<(WindowId, ElementId)>> = const { RefCell::new(None) };
}

pub fn hold(id: impl Into<ElementId>, window: &Window) {
    let window = window.window_handle().window_id();
    HELD.with_borrow_mut(|held| *held = Some((window, id.into())));
}

fn is_held(id: &ElementId, window: &Window) -> bool {
    let window = window.window_handle().window_id();
    HELD.with_borrow(|held| held.as_ref().is_some_and(|(known, held)| *known == window && held == id))
}

fn let_go() {
    HELD.with_borrow_mut(|held| *held = None);
}

fn place_in(area: Bounds<Pixels>, at: Point<Pixels>) -> Place {
    let part = |at: Pixels, start: Pixels, side: Pixels| ((at - start) / side.max(px(1.))).clamp(0., 1.);
    point(part(at.x, area.left(), area.size.width), part(at.y, area.top(), area.size.height))
}

pub fn held(id: impl Into<ElementId>, act: impl Fn(Place, &mut Window, &mut App) + 'static) -> impl IntoElement {
    let id = id.into();
    canvas(
        |area, window, _| window.insert_hitbox(area, HitboxBehavior::Normal),
        move |area, hitbox, window, _| {
            let act = std::rc::Rc::new(act);
            let (pressed, press) = (id.clone(), act.clone());
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if phase.bubble() && event.button == MouseButton::Left && hitbox.is_hovered(window) {
                    hold(pressed.clone(), window);
                    press(place_in(area, event.position), window, cx);
                }
            });
            let moved = id.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if !phase.capture() || !is_held(&moved, window) {
                    return;
                }
                if event.pressed_button == Some(MouseButton::Left) {
                    act(place_in(area, event.position), window, cx);
                    cx.stop_propagation();
                } else {
                    let_go();
                }
            });
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, _| {
                if phase.capture() && event.button == MouseButton::Left && is_held(&id, window) {
                    let_go();
                }
            });
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::place_in;
    use gpui::{Bounds, point, px, size};

    #[test]
    fn a_place_stays_inside_even_when_the_pointer_leaves() {
        let area = Bounds::new(point(px(100.), px(50.)), size(px(200.), px(18.)));
        assert_eq!(place_in(area, point(px(200.), px(400.))), point(0.5, 1.));
        assert_eq!(place_in(area, point(px(-30.), px(59.))), point(0., 0.5));
        assert_eq!(place_in(area, point(px(900.), px(0.))), point(1., 0.));
    }
}
