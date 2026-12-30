use super::cards::card;
use crate::main_window::MainWindow;
use crate::style::*;
use crate::taskbar::settings::Part;
use gpui::prelude::*;
use gpui::*;

const MAIN: [(&str, &[Part]); 7] = [
    ("start", &[Part::Start]),
    ("hub", &[Part::Wheel]),
    ("tray", &[Part::Hidden, Part::Quick]),
    ("notices", &[Part::Notices]),
    ("open", &[Part::Windows, Part::Apps]),
    ("media", &[Part::Media]),
    ("clock", &[Part::Clock]),
];

struct Shown {
    id: usize,
    icon: Svg,
    name: SharedString,
    is_on: bool,
    parts: Vec<Part>,
}

fn icon_of(part: Part) -> Svg {
    match part {
        Part::Start => icon!("grid"),
        Part::Windows | Part::Apps => icon!("window"),
        Part::Pins => icon!("pin"),
        Part::Search => icon!("search"),
        Part::Tasks => icon!("tasks"),
        Part::Widgets => icon!("widgets"),
        Part::Wheel => icon!("logo-small"),
        Part::Media => icon!("media"),
        Part::Music => icon!("pulse"),
        Part::Network => icon!("globe"),
        Part::Processor => icon!("chip"),
        Part::Memory => icon!("memory"),
        Part::Battery => icon!("battery"),
        Part::Volume => icon!("sound"),
        Part::Work => icon!("stopwatch"),
        Part::Hidden | Part::Quick => icon!("display"),
        Part::Clock => icon!("clock"),
        Part::Notices => icon!("bell"),
        Part::Desktop => icon!("maximize"),
    }
}

impl MainWindow {
    pub fn active_card(&self, cx: &mut Context<Self>) -> Div {
        let shown = self.shown_parts();
        let count = shown.iter().filter(|shown| shown.is_on).count();
        let half = shown.len().div_ceil(2);
        let mut rows: Vec<_> = shown.into_iter().map(|shown| self.active_row(shown, cx)).collect();
        let last = rows.split_off(half);
        let column = |rows: Vec<Div>| div().flex().flex_col().flex_1().min_w_0().children(rows);
        let content = div().flex().items_start().gap(px(26.)).child(column(rows)).child(column(last));
        card(icon!("puzzle"), self.counted_text("taskbar.look.parts", count), content)
    }

    fn shown_parts(&self) -> Vec<Shown> {
        let parts = &self.settings.taskbar.style.parts;
        let main = MAIN.iter().map(|(name, group)| Shown {
            id: group[0] as usize,
            icon: icon_of(group[0]),
            name: self.text(&format!("taskbar.look.{name}")),
            is_on: group.iter().any(|part| parts.has(*part)),
            parts: group.to_vec(),
        });
        let is_main = |part: Part| MAIN.iter().any(|(_, group)| group.contains(&part));
        let others = Part::ALL.iter().filter(|part| !is_main(**part) && (parts.has(**part) || self.bar.left_out.contains(part)));
        let others = others.map(|part| Shown {
            id: *part as usize,
            icon: icon_of(*part),
            name: self.text(&format!("taskbar.part.{}", part.name())),
            is_on: parts.has(*part),
            parts: vec![*part],
        });
        main.chain(others).collect()
    }

    fn active_row(&self, shown: Shown, cx: &mut Context<Self>) -> Div {
        let Shown { id, icon, name, is_on, parts } = shown;
        let color = if is_on { highlight_color() } else { muted_color() };
        let mark = tick(is_on);
        let change = move |this: &mut Self, cx: &mut Context<Self>| this.turn_parts(&parts, !is_on, cx);
        let change = std::rc::Rc::new(change);
        let press = change.clone();
        let label = div()
            .id(("active", id))
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .gap(px(9.))
            .h_full()
            .cursor_pointer()
            .child(mark)
            .child(icon.size(px(16.)).flex_shrink_0().text_color(rgb(color)))
            .child(div().min_w_0().truncate().text_size(font_size(13.2)).child(name.clone()))
            .on_click(cx.listener(move |this, _, _, cx| press(this, cx)));
        let switch = switch(("active_switch", id), is_on, name).on_click(cx.listener(move |this, _, _, cx| change(this, cx)));
        div().flex().items_center().gap(px(10.)).h(px(25.)).child(label).child(switch)
    }
}

pub fn tick(is_on: bool) -> Div {
    let color = highlight_color();
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .size(px(15.))
        .rounded(corner_size(3.5))
        .border_1()
        .border_color(rgb(if is_on { color } else { muted_color() }))
        .when(is_on, |mark| mark.bg(rgb(color)).child(icon!("check").size(px(12.)).text_color(rgb(on_highlight()))))
}
