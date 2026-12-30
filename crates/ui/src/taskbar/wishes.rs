use super::link::Wish;
use super::settings::{Group, Pin};
use crate::main_window::Page;
use crate::wheel::{open_wheel, run_tool, show_main, update_main};
use gpui::App;

pub fn fulfil(wish: Wish, cx: &mut App) {
    match wish {
        Wish::OpenSettings => {
            show_main(Some(Box::new(|main, _, cx| main.go_to(Page::Taskbar, cx))), cx);
        }
        Wish::OpenApp => show_main(None, cx),
        Wish::OpenWheel => open_wheel(cx),
        Wish::Tool(tool) => run_tool(tool, cx),
        Wish::StopFilm => update_main(cx, |main, cx| main.finish_video(cx)),
        Wish::PauseFilm => update_main(cx, |main, cx| {
            main.filming.toggle_pause();
            cx.notify();
        }),
        Wish::Close => update_main(cx, |main, cx| main.toggle_taskbar(false, cx)),
        Wish::Pin(targets) => update_main(cx, |main, cx| main.pin_files(targets, cx)),
        Wish::Style(name) => update_main(cx, |main, cx| main.choose_style_named(&name, cx)),
        Wish::Above(program) => update_main(cx, |main, cx| main.toggle_above(&program, cx)),
        Wish::Put { pin, at } => update_main(cx, |main, cx| {
            main.change_pins(
                |pins| {
                    if matches!(*pin, Pin::Group(_)) || !pins.contains(&pin) {
                        pins.insert(at.min(pins.len()), *pin);
                    }
                },
                cx,
            );
        }),
        Wish::Move { from, to } => {
            update_main(cx, |main, cx| main.change_pins(|pins| moved(pins, from, to), cx));
        }
        Wish::Join { from, to } => {
            let name = |main: &crate::main_window::MainWindow| main.text("taskbar.group").to_string();
            update_main(cx, |main, cx| {
                let name = name(main);
                main.change_pins(|pins| joined(pins, from, to, name), cx);
            });
        }
        Wish::Remove(at) => update_main(cx, |main, cx| {
            main.change_pins(
                |pins| {
                    if at < pins.len() {
                        pins.remove(at);
                    }
                },
                cx,
            );
        }),
    }
}

pub fn moved(pins: &mut Vec<Pin>, from: usize, to: usize) {
    if from < pins.len() && to < pins.len() {
        let pin = pins.remove(from);
        pins.insert(to, pin);
    }
}

pub fn joined(pins: &mut Vec<Pin>, from: usize, to: usize, name: String) {
    if from == to || from.max(to) >= pins.len() {
        return;
    }
    let Pin::Link(link) = pins[from].clone() else {
        return;
    };
    match &mut pins[to] {
        Pin::Group(group) => group.links.push(link),
        Pin::Link(first) => {
            let links = vec![std::mem::take(first), link];
            pins[to] = Pin::Group(Group { name, links });
        }
        Pin::Tool(_) => return,
    }
    pins.remove(from);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::taskbar::settings::Link;
    use crate::wheel::Tool;

    fn pins() -> Vec<Pin> {
        let link = |name: &str| Pin::Link(Link { name: name.into(), ..Link::default() });
        vec![link("a"), Pin::Tool(Tool::Ruler), link("b"), link("c")]
    }

    #[test]
    fn pins_change_their_places() {
        let mut pins = pins();
        let first = pins[0].clone();
        moved(&mut pins, 0, 3);
        assert_eq!(pins[3], first);
        moved(&mut pins, 9, 0);
        assert_eq!(pins.len(), 4);
    }

    #[test]
    fn shortcuts_become_a_group() {
        let mut pins = pins();
        joined(&mut pins, 0, 2, "Group".into());
        joined(&mut pins, 2, 1, "Group".into());
        joined(&mut pins, 0, 1, "Group".into());
        assert_eq!(pins.len(), 2);
        let sizes = |pin: &Pin| matches!(pin, Pin::Group(group) if group.links.len() == 3);
        assert!(sizes(&pins[1]), "{pins:?}");
    }
}
