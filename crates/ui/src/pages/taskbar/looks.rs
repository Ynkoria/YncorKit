use super::picks::Pick;
use super::rows::{Range, aside, chips, row, rows};
use crate::main_window::{Hue, MainWindow};
use crate::style::*;
use crate::taskbar::settings::{
    Align, BarStyle, Fill, GAP, GROWTH, Guard, Ink, LETTERS, Mark, PART_GAP, Ready, SIGNS, SPACING,
    Shape, Space, Special,
};
use gpui::prelude::*;
use gpui::{Context, Div, div, px};
use yncorkit_platform::bar::Edge;

const WINDOWS_SETTINGS: &str = "ms-settings:taskbar";
pub const OPACITY: Range = Range::new("opacity", [0, 100], 5, "percent");
pub const DIM: Range = Range::new("dim", [0, 90], 5, "percent");
pub const GLOW: Range = Range::new("glow", [10, 100], 5, "percent");
const ANGLE: Range = Range::new("angle", [0, 355], 5, "°");
const AWAY: Range = Range::new("gap", GAP, 1, "px");
const CORNER: Range = Range::new("corner", [0, 100], 5, "percent");
const SIGN: Range = Range::new("signs", SIGNS, 1, "px");
const LETTER: Range = Range::new("letters", LETTERS, 1, "px");
const APART: Range = Range::new("part_gap", PART_GAP, 1, "px");
const BETWEEN: Range = Range::new("spacing", SPACING, 1, "px");
const LARGEST: Range = Range::new("growth", GROWTH, 5, "percent");
const WAIT: Range = Range::new("hides_after", [200, 3000], 100, "ms");

impl MainWindow {
    fn more(&self) -> bool {
        self.bar.shows_more
    }

    pub fn bar_colors(&self, cx: &mut Context<Self>) -> Div {
        let color = &self.settings.taskbar.style.color;
        let fill = color.fill;
        let set_fill = |style: &mut BarStyle, fill| style.color.fill = fill;
        let mut hues = Vec::new();
        if matches!(fill, Fill::Solid | Fill::Gradient | Fill::Glass) {
            hues.push(self.hue_button(Hue::First, "first_color", cx));
        }
        if fill == Fill::Gradient {
            hues.push(self.hue_button(Hue::Second, "second_color", cx));
        }
        let has_hues = !hues.is_empty();
        let mut list = rows()
            .child(self.bar_choices("fill", Fill::ALL, Fill::name, fill, set_fill, cx))
            .child(muted(12.5).child(self.text(&format!("taskbar.fill.{}_hint", fill.name()))));
        if has_hues {
            list = list.child(row(self.text("taskbar.colors"), chips().justify_end().children(hues)));
        }
        list = list.children(self.hue_card(&[Hue::First, Hue::Second], cx));
        if fill == Fill::Gradient {
            list = list.child(self.bar_slider(&ANGLE, |style| &mut style.color.angle, cx));
        }
        list = match fill {
            Fill::Ambience => list
                .child(self.bar_slider(&GLOW, |style| &mut style.color.glow, cx))
                .child(self.bar_slider(&DIM, |style| &mut style.color.dim, cx)),
            Fill::Soft => list.child(self.bar_slider(&DIM, |style| &mut style.color.dim, cx)),
            Fill::Clear | Fill::Theme | Fill::Windows => list,
            _ => list.child(self.bar_slider(&OPACITY, |style| &mut style.color.opacity, cx)),
        };
        list = list.child(self.bar_switch("has_light", |style| &mut style.color.has_light, cx));
        if color.has_light {
            let button = self.hue_button(Hue::Light, "light_color", cx);
            list = list
                .child(aside(self.text("taskbar.light_color"), button))
                .children(self.hue_card(&[Hue::Light], cx));
        }
        if !self.more() {
            return list;
        }
        let guards = |style: &mut BarStyle, guard| style.color.guard = guard;
        let inks = |style: &mut BarStyle, ink| style.color.ink = ink;
        let own = (color.ink == Ink::Own).then(|| {
            aside(self.text("taskbar.ink_color"), self.hue_button(Hue::Ink, "ink_color", cx))
        });
        let ink_card = self.hue_card(&[Hue::Ink], cx);
        list.child(self.bar_switch("has_border", |style| &mut style.color.has_border, cx))
            .child(self.bar_choices("ink", Ink::ALL, Ink::name, color.ink, inks, cx))
            .children(own)
            .children(ink_card)
            .child(self.bar_choices("guard", Guard::ALL, Guard::name, color.guard, guards, cx))
            .child(self.bar_choices(
                "on_desktop",
                Special::ALL,
                Special::name,
                color.on_desktop,
                |style, wanted| style.color.on_desktop = wanted,
                cx,
            ))
            .child(self.bar_choices(
                "on_filled",
                Special::ALL,
                Special::name,
                color.on_filled,
                |style, wanted| style.color.on_filled = wanted,
                cx,
            ))
    }

    pub fn bar_shape(&self, cx: &mut Context<Self>) -> Div {
        let shape = &self.settings.taskbar.style.shape;
        let set_shape = |style: &mut BarStyle, wanted| style.shape.shape = wanted;
        let set_edge = |style: &mut BarStyle, wanted| style.shape.edge = wanted;
        let mut list = rows()
            .child(self.bar_choices("shape", Shape::ALL, Shape::name, shape.shape, set_shape, cx))
            .child(self.bar_choices("edge", &Edge::ALL, Edge::name, shape.edge, set_edge, cx))
            .child(self.bar_slider(&SIGN, |style| &mut style.shape.sign_size, cx))
            .child(self.bar_slider(&LETTER, |style| &mut style.shape.letter_size, cx));
        if shape.floats() {
            list = list
                .child(self.bar_slider(&CORNER, |style| &mut style.shape.corner, cx))
                .child(self.bar_slider(&AWAY, |style| &mut style.shape.gap, cx));
        }
        list = list.child(self.bar_switch("grows", |style| &mut style.shape.grows, cx));
        if shape.grows {
            list = list.child(self.bar_slider(&LARGEST, |style| &mut style.shape.growth, cx));
        }
        if !self.more() {
            return list;
        }
        list = list
            .child(self.bar_slider(&BETWEEN, |style| &mut style.shape.spacing, cx))
            .child(self.bar_slider(&APART, |style| &mut style.shape.part_gap, cx))
            .child(self.bar_switch("is_bold", |style| &mut style.shape.is_bold, cx));
        if shape.shape == Shape::Island {
            list = list.child(self.bar_switch("fills_width", |style| &mut style.shape.fills_width, cx));
        }
        if matches!(shape.shape, Shape::Island | Shape::Dock) {
            let set = |style: &mut BarStyle, wanted| style.shape.align = wanted;
            list = list.child(self.bar_choices("align", Align::ALL, Align::name, shape.align, set, cx));
        }
        let marks = |style: &mut BarStyle, wanted| style.shape.mark = wanted;
        list.child(self.bar_choices("mark", Mark::ALL, Mark::name, shape.mark, marks, cx))
            .child(self.bar_switch("names", |style| &mut style.shape.names, cx))
            .child(self.bar_switch("separators", |style| &mut style.shape.separators, cx))
    }

    pub fn bar_behavior(&self, cx: &mut Context<Self>) -> Div {
        let behavior = &self.settings.taskbar.style.behavior;
        let set = |style: &mut BarStyle, wanted| style.behavior.space = wanted;
        let space = behavior.space;
        let hides_windows = self.settings.taskbar.hides_windows;
        let text = self.text("taskbar.hides_windows");
        let hide = switch("hides_windows", hides_windows, text.clone())
            .on_click(cx.listener(move |this, _, _, cx| this.hide_windows_bar(!hides_windows, cx)));
        let hide = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(14.))
            .min_h(px(28.))
            .child(muted(13.5).flex_1().min_w_0().child(text))
            .child(hide);
        let text = self.text("taskbar.windows_settings");
        let open = button("windows_bar_settings", ButtonKind::Plain, Some(icon!("window")), text)
            .on_click(cx.listener(|_, _, _, cx| cx.open_url(WINDOWS_SETTINGS)));
        let top_note = muted(12.5).flex_1().min_w_0().child(self.text("taskbar.windows_top_hint"));
        let mut list = rows()
            .child(hide)
            .child(muted(12.5).child(self.text("taskbar.hides_windows_hint")))
            .child(div().flex().items_center().gap(px(14.)).child(top_note).child(open))
            .child(self.bar_choices("space", Space::ALL, Space::name, space, set, cx))
            .child(muted(12.5).child(self.text(&format!("taskbar.space.{}_hint", space.name()))));
        if space == Space::Hide {
            list = list.child(self.bar_slider(&WAIT, |style| &mut style.behavior.hides_after, cx));
        }
        if space == Space::Float {
            list = list.child(self.bar_above(cx));
        }
        if self.bar.screens.len() > 1 {
            let used = self.settings.taskbar.screen.clone();
            let main = Pick::new(self.text("taskbar.main_screen"), used.is_none(), |this, cx| {
                this.change_bar(|bar| bar.screen = None, cx);
            });
            let others = self.bar.screens.iter().enumerate().filter(|(_, screen)| !screen.is_main);
            let others = others.map(|(place, screen)| {
                let name = screen.name.clone();
                let text = self.counted_text("taskbar.screen", place + 1);
                Pick::new(text, used.as_ref() == Some(&name), move |this, cx| {
                    this.change_bar(|bar| bar.screen = Some(name.clone()), cx);
                })
            });
            let picks = std::iter::once(main).chain(others).collect();
            let picker = self.picker("screen", "taskbar.main_screen", picks, cx);
            list = list.child(aside(self.text("taskbar.screens"), picker));
        }
        list.child(self.bar_switch("scroll_changes_sound", |style| &mut style.behavior.scroll_changes_sound, cx))
            .child(self.bar_switch("middle_closes", |style| &mut style.behavior.middle_closes, cx))
            .child(muted(12.5).child(self.text("taskbar.full_screen_note")))
    }

    fn bar_above(&self, cx: &mut Context<Self>) -> Div {
        let above = &self.settings.taskbar.above;
        let name_of = |program: &String| {
            let known = self.bar.open_apps.iter().find(|(stem, _)| stem == program);
            known.map_or_else(|| program.clone(), |(_, name)| name.clone())
        };
        let free = self.bar.open_apps.iter().filter(|(stem, _)| !above.contains(stem));
        let picks = free.map(|(stem, name)| {
            let stem = stem.clone();
            Pick::new(name.clone().into(), false, move |this, cx| this.toggle_above(&stem, cx))
        });
        let picker = self.picker("above", "taskbar.above.add", picks.collect(), cx);
        let chosen = above.iter().enumerate().map(|(place, program)| {
            let text = name_of(program);
            let program = program.clone();
            let remove = icon_button(("above", place), icon!("close"), self.text("taskbar.above.remove"))
                .h(px(28.))
                .on_click(cx.listener(move |this, _, _, cx| this.toggle_above(&program, cx)));
            div().flex().items_center().gap(px(3.)).child(muted(13.).child(text)).child(remove)
        });
        let chosen: Vec<_> = chosen.collect();
        let has_chosen = !chosen.is_empty();
        rows()
            .child(aside(self.text("taskbar.above.title"), picker))
            .when(has_chosen, |list| list.child(chips().flex_none().children(chosen)))
            .child(muted(12.5).child(self.text("taskbar.above.hint")))
    }

    fn every_look(&self, cx: &mut Context<Self>) -> Div {
        let used = &self.settings.taskbar.style;
        let ready = Ready::ALL.iter().map(|ready| {
            let (ready, text) = (*ready, self.text(&format!("taskbar.ready.{}", ready.name())));
            Pick::new(text, ready.style() == *used, move |this, cx| this.choose_ready(ready, cx))
        });
        let saved = self.settings.taskbar.saved.iter().map(|saved| {
            let style = saved.style.clone();
            let is_used = saved.style == *used;
            Pick::new(saved.name.clone().into(), is_used, move |this, cx| this.use_style(style.clone(), cx))
        });
        let picks = ready.chain(saved).collect();
        aside(self.text("taskbar.ready_styles"), self.picker("ready", "taskbar.own_look", picks, cx))
    }

    pub fn bar_saved(&self, cx: &mut Context<Self>) -> Div {
        let saved = self.settings.taskbar.saved.iter().enumerate().map(|(place, saved)| {
            let style = saved.style.clone();
            let is_used = saved.style == self.settings.taskbar.style;
            let remove = icon_button(("forget_style", place), icon!("close"), self.text("taskbar.forget_style"))
                .h(px(28.))
                .on_click(cx.listener(move |this, _, _, cx| this.forget_bar_style(place, cx)));
            let name = chip(("saved", place), saved.name.clone().into(), is_used)
                .on_click(cx.listener(move |this, _, _, cx| this.use_style(style.clone(), cx)));
            div().flex().gap(px(3.)).child(name).child(remove)
        });
        let saved: Vec<_> = saved.collect();
        let has_saved = !saved.is_empty();
        let save = button("save_style", ButtonKind::Plain, Some(icon!("add")), self.text("taskbar.save_style"))
            .on_click(cx.listener(|this, _, _, cx| this.save_bar_style(cx)));
        let export = button("export_style", ButtonKind::Plain, Some(icon!("export")), self.text("taskbar.export"))
            .on_click(cx.listener(|this, _, _, cx| this.export_style(cx)));
        let import = button("import_style", ButtonKind::Plain, Some(icon!("download")), self.text("taskbar.import"))
            .on_click(cx.listener(|this, _, _, cx| this.import_style(cx)));
        let keep = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .child(div().w(px(220.)).child(self.bar.name.clone()))
            .child(save)
            .child(export)
            .child(import);
        let looks = rows().child(self.every_look(cx));
        looks.when(has_saved, |list| list.child(chips().flex_none().children(saved))).child(keep)
    }
}
