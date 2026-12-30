use super::MainWindow;
use crate::taskbar::drawable;
use crate::taskbar::settings::{Part, Pin, Ready};
use gpui::*;
use yncorkit_platform::bar::icon_of;

const FACE: u32 = 34;

impl MainWindow {
    pub fn try_look(&mut self, ready: Ready, cx: &mut Context<Self>) {
        let used = &self.settings.taskbar.style;
        if !Ready::ALL.iter().any(|ready| ready.style() == *used) {
            self.bar.own = Some(used.clone());
        }
        self.choose_ready(ready, cx);
    }

    pub fn own_look(&mut self, cx: &mut Context<Self>) {
        if let Some(own) = self.bar.own.clone() {
            self.use_style(own, cx);
        }
    }

    pub fn turn_parts(&mut self, parts: &[Part], is_on: bool, cx: &mut Context<Self>) {
        for part in parts {
            self.bar.left_out.retain(|known| known != part);
            if !is_on {
                self.bar.left_out.push(*part);
            }
        }
        let wanted = if is_on && parts.contains(&Part::Windows) { &parts[..1] } else { parts };
        self.change_style(|style| wanted.iter().for_each(|part| style.parts.turn(*part, is_on)), cx);
    }

    pub fn drop_pin(&mut self, place: usize, cx: &mut Context<Self>) {
        let Some(pin) = self.settings.taskbar.pins.get(place).cloned() else {
            return;
        };
        self.bar.dropped.push(pin);
        self.change_pins(
            |pins| {
                pins.remove(place);
            },
            cx,
        );
    }

    pub fn take_pin_back(&mut self, place: usize, cx: &mut Context<Self>) {
        if place < self.bar.dropped.len() {
            let pin = self.bar.dropped.remove(place);
            self.add_pins(vec![pin], cx);
            cx.notify();
        }
    }

    pub(super) fn read_faces(&mut self, cx: &mut Context<Self>) {
        let pins = self.settings.taskbar.pins.iter().chain(&self.bar.dropped);
        let targets = pins.filter_map(|pin| match pin {
            Pin::Link(link) if !link.is_site() => Some(link.target.clone()),
            _ => None,
        });
        let new: Vec<_> = targets.filter(|target| !self.bar.faces.contains_key(target)).collect();
        for target in new {
            self.bar.faces.insert(target.clone(), None);
            let wanted = target.clone();
            let job = cx.background_spawn(async move { icon_of(&wanted, FACE).and_then(drawable) });
            cx.spawn(async move |this, cx| {
                let face = job.await;
                let _ = this.update(cx, |this, cx| {
                    this.bar.faces.insert(target, face);
                    this.show_faces(cx);
                    cx.notify();
                });
            })
            .detach();
        }
    }

    fn show_faces(&self, cx: &mut Context<Self>) {
        let faces = self.bar.faces.iter().filter_map(|(target, face)| Some((target.clone(), face.clone()?))).collect();
        self.bar.preview.update(cx, |preview, cx| preview.show_faces(faces, cx));
    }

    pub(super) fn forget_faces(&mut self, cx: &mut Context<Self>) {
        let old: Vec<_> = self.bar.faces.drain().filter_map(|(_, face)| face).collect();
        self.show_faces(cx);
        cx.defer(move |cx| old.into_iter().for_each(|face| cx.drop_image(face, None)));
        (self.bar.dropped, self.bar.left_out) = (Vec::new(), Vec::new());
        self.bar.adds_pins = false;
    }
}
