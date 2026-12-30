use super::active::tick;
use super::cards::card;
use super::contents::Shadow;
use super::rows::{chips, rows};
use crate::main_window::MainWindow;
use crate::style::*;
use crate::taskbar::settings::Pin;
use crate::wheel::{APP_TOOLS, WHEEL_TOOLS};
use gpui::prelude::*;
use gpui::*;

const MOST_APPS: usize = 40;

#[derive(Clone, Copy)]
struct DraggedPin(usize);

impl MainWindow {
    pub fn quick_card(&self, cx: &mut Context<Self>) -> Div {
        let pins = &self.settings.taskbar.pins;
        let shown: Vec<_> = pins.iter().enumerate().map(|(place, pin)| self.pin_chip(place, pin, cx)).collect();
        let left: Vec<_> = self.bar.dropped.iter().enumerate().map(|(place, pin)| self.dropped_chip(place, pin, cx)).collect();
        let is_empty = shown.is_empty() && left.is_empty();
        let is_open = self.bar.adds_pins;
        let add = button("add_pins", ButtonKind::Primary, Some(icon!("add")), self.text("taskbar.look.add"))
            .on_click(cx.listener(|this, _, _, cx| {
                this.bar.adds_pins = !this.bar.adds_pins;
                cx.notify();
            }));
        let content = rows()
            .when(is_empty, |list| list.child(muted(13.).child(self.text("taskbar.no_pins"))))
            .when(!is_empty, |list| list.child(chips().flex_none().children(shown).children(left)))
            .child(div().flex().child(add))
            .children(is_open.then(|| arrive("add_pins_card", [0., -6.], self.pin_adder(cx))));
        card(icon!("bolt"), self.counted_text("taskbar.look.quick", pins.len()), content)
    }

    fn pin_adder(&self, cx: &mut Context<Self>) -> Div {
        let file = button("pin_file", ButtonKind::Plain, Some(icon!("document")), self.text("taskbar.add_file"))
            .on_click(cx.listener(|this, _, _, cx| this.choose_pin_files(false, cx)));
        let folder = button("pin_folder", ButtonKind::Plain, Some(icon!("folder")), self.text("taskbar.add_folder"))
            .on_click(cx.listener(|this, _, _, cx| this.choose_pin_files(true, cx)));
        let app = button("pin_app", ButtonKind::Plain, Some(icon!("grid")), self.text("taskbar.add_app"))
            .on_click(cx.listener(|this, _, _, cx| this.toggle_apps(cx)));
        let tool = button("pin_tool", ButtonKind::Plain, Some(icon!("toolbox")), self.text("taskbar.add_tool"))
            .on_click(cx.listener(|this, _, _, cx| {
                this.bar.shows_tools = !this.bar.shows_tools;
                cx.notify();
            }));
        let site = button("pin_site", ButtonKind::Plain, Some(icon!("globe")), self.text("taskbar.add_site"))
            .on_click(cx.listener(|this, _, _, cx| this.pin_site(cx)));
        let site = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(div().flex_1().min_w_0().child(self.bar.site.clone()))
            .child(site);
        rows()
            .child(div().flex().flex_wrap().gap(px(8.)).children([app, tool, file, folder]))
            .children(self.bar.shows_tools.then(|| self.tool_picker(cx)))
            .children(self.bar.shows_apps.then(|| self.app_picker(cx)))
            .child(site)
            .child(muted(12.5).child(self.text("taskbar.pins_hint")))
    }

    fn pin_face(&self, pin: &Pin) -> (AnyElement, SharedString) {
        let sign = |icon: Svg| icon.size(px(16.)).flex_shrink_0().text_color(rgb(highlight_color())).into_any_element();
        match pin {
            Pin::Tool(tool) => (sign(tool.icon()), self.text(&format!("wheel.tool.{}", tool.name()))),
            Pin::Link(link) if link.is_site() => (sign(icon!("globe")), link.name.clone().into()),
            Pin::Link(link) => {
                let picture = self.bar.faces.get(&link.target).cloned().flatten();
                let face = picture.map(|picture| img(picture).size(px(17.)).flex_shrink_0().into_any_element());
                (face.unwrap_or_else(|| sign(icon!("window"))), link.name.clone().into())
            }
            Pin::Group(group) => (sign(icon!("folder")), format!("{} ({})", group.name, group.links.len()).into()),
        }
    }

    fn pin_box(&self, id: ElementId, pin: &Pin, is_on: bool) -> (Stateful<Div>, SharedString) {
        let (face, name) = self.pin_face(pin);
        let chip = div()
            .id(id)
            .role(Role::CheckBox)
            .aria_label(name.clone())
            .aria_toggled(if is_on { Toggled::True } else { Toggled::False })
            .tab_index(0)
            .flex()
            .items_center()
            .gap(px(8.))
            .h(px(28.))
            .max_w(px(210.))
            .px(px(9.))
            .rounded(corner_size(7.))
            .border_1()
            .border_color(line_color())
            .bg(shade(if is_on { 0x10 } else { 0x04 }))
            .text_size(font_size(12.8))
            .cursor_pointer()
            .hover(|style| style.bg(shade(0x1a)))
            .focus_visible(|style| style.border_color(rgb(text_color())))
            .child(tick(is_on))
            .child(face)
            .child(div().min_w_0().truncate().child(name.clone()));
        (chip, name)
    }

    fn pin_chip(&self, place: usize, pin: &Pin, cx: &mut Context<Self>) -> Stateful<Div> {
        let (chip, name) = self.pin_box(("pin", place).into(), pin, true);
        chip.on_click(cx.listener(move |this, _, _, cx| this.drop_pin(place, cx)))
            .on_drag(DraggedPin(place), move |_, _, _, cx| cx.new(|_| Shadow(name.clone())))
            .drag_over::<DraggedPin>(|style, _, _, _| style.bg(faded(highlight_color(), 0x40)))
            .on_drop(cx.listener(move |this, dragged: &DraggedPin, _, cx| {
                let from = dragged.0;
                this.change_pins(|pins| crate::taskbar::moved(pins, from, place), cx);
            }))
    }

    fn dropped_chip(&self, place: usize, pin: &Pin, cx: &mut Context<Self>) -> Stateful<Div> {
        let (chip, _) = self.pin_box(("dropped", place).into(), pin, false);
        chip.opacity(0.7).on_click(cx.listener(move |this, _, _, cx| this.take_pin_back(place, cx)))
    }

    fn tool_picker(&self, cx: &mut Context<Self>) -> Div {
        let tools = WHEEL_TOOLS.into_iter().chain(APP_TOOLS).map(|tool| {
            let is_there = self.settings.taskbar.pins.contains(&Pin::Tool(tool));
            chip(("tool", tool as usize), self.text(&format!("wheel.tool.{}", tool.name())), is_there)
                .on_click(cx.listener(move |this, _, _, cx| this.toggle_tool_pin(tool, cx)))
        });
        chips().flex_none().children(tools.collect::<Vec<_>>())
    }

    fn app_picker(&self, cx: &mut Context<Self>) -> Div {
        let wanted = self.bar.app_search.read(cx).text().trim().to_lowercase();
        let list = match &self.bar.apps {
            None => muted(13.).child(self.text("taskbar.reading_apps")).into_any_element(),
            Some(apps) => {
                let found = apps.iter().filter(|app| app.name.to_lowercase().contains(&wanted));
                let found: Vec<_> = found
                    .take(MOST_APPS)
                    .enumerate()
                    .map(|(place, app)| {
                        let text = app.name.clone().into();
                        let app = app.clone();
                        chip(("app", place), text, false)
                            .on_click(cx.listener(move |this, _, _, cx| this.pin_app(&app, cx)))
                    })
                    .collect();
                if found.is_empty() {
                    self.no_results().into_any_element()
                } else {
                    chips().flex_none().children(found).into_any_element()
                }
            }
        };
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .p(px(12.))
            .rounded(corner_size(10.))
            .border_1()
            .border_color(line_color())
            .bg(shade(0x08))
            .child(div().w(px(260.)).child(self.bar.app_search.clone()))
            .child(list)
    }
}
