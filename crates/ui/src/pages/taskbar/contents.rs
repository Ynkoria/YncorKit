use super::picks::Pick;
use super::rows::rows;
use crate::main_window::MainWindow;
use crate::style::*;
use crate::taskbar::settings::{Part, Side};
use gpui::prelude::*;
use gpui::*;

#[derive(Clone, Copy)]
struct DraggedPart(Part);

pub struct Shadow(pub SharedString);

impl Render for Shadow {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let label = div().px(px(10.)).py(px(5.)).rounded(corner_size(6.)).bg(rgb(tone(0x43454c)));
        label.font(app_font()).text_size(font_size(12.5)).text_color(rgb(text_color())).child(self.0.clone())
    }
}

impl MainWindow {
    pub fn bar_parts(&self, cx: &mut Context<Self>) -> Div {
        let sides: Vec<_> = Side::ALL.iter().map(|side| self.part_column(*side, cx)).collect();
        rows()
            .child(muted(12.5).child(self.text("taskbar.parts_hint")))
            .child(div().flex().items_start().gap(px(12.)).children(sides))
            .child(self.bar_switch("seconds", |style| &mut style.parts.seconds, cx))
            .child(self.bar_switch("date", |style| &mut style.parts.date, cx))
            .child(self.bar_switch("only_used", |style| &mut style.parts.only_used, cx))
    }

    fn part_column(&self, side: Side, cx: &mut Context<Self>) -> Stateful<Div> {
        let parts = &self.settings.taskbar.style.parts;
        let shown = parts.of(side).iter().map(|part| self.part_row(*part, side, cx));
        let shown: Vec<_> = shown.collect();
        let missing = Part::ALL.iter().filter(|part| !parts.has(**part)).map(|part| {
            let part = *part;
            Pick::new(self.text(&format!("taskbar.part.{}", part.name())), false, move |this, cx| {
                this.change_style(|style| style.parts.put(part, Some(side)), cx);
            })
        });
        let id = match side {
            Side::Left => "add_left",
            Side::Middle => "add_middle",
            Side::Right => "add_right",
        };
        let add = self.picker(id, "taskbar.add_part", missing.collect(), cx);
        div()
            .id(("part_side", side as usize))
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(px(6.))
            .p(px(12.))
            .rounded(corner_size(10.))
            .border_1()
            .border_color(line_color())
            .bg(shade(0x08))
            .drag_over::<DraggedPart>(|style, _, _, _| style.border_color(rgb(highlight_color())))
            .on_drop(cx.listener(move |this, dragged: &DraggedPart, _, cx| {
                let part = dragged.0;
                this.change_style(|style| style.parts.place(part, side, None), cx);
            }))
            .child(title(13., self.text(&format!("taskbar.side.{}", side.name()))))
            .children(shown)
            .child(div().pt(px(4.)).child(add))
    }

    fn part_row(&self, part: Part, side: Side, cx: &mut Context<Self>) -> Stateful<Div> {
        let text = self.text(&format!("taskbar.part.{}", part.name()));
        let id = part as usize;
        let shown = text.clone();
        let remove = icon_button(("part_remove", id), icon!("close"), self.text("taskbar.unpin"))
            .h(px(24.))
            .px(px(4.))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.change_style(|style| style.parts.put(part, None), cx);
            }));
        div()
            .id(("part", id))
            .aria_label(text.clone())
            .tab_index(0)
            .flex()
            .items_center()
            .gap(px(8.))
            .h(px(32.))
            .pl(px(9.))
            .pr(px(4.))
            .rounded(corner_size(7.))
            .border_1()
            .border_color(line_color())
            .bg(shade(0x10))
            .text_size(font_size(13.))
            .cursor(CursorStyle::OpenHand)
            .focus_visible(|style| style.border_color(rgb(text_color())))
            .child(icon!("list").size(px(13.)).flex_shrink_0().text_color(rgb(muted_color())))
            .child(div().flex_1().min_w_0().truncate().child(text))
            .child(remove)
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
                let forward = match event.keystroke.key.as_str() {
                    "left" | "up" => false,
                    "right" | "down" => true,
                    _ => return,
                };
                this.change_style(|style| style.parts.shift(part, forward), cx);
            }))
            .on_drag(DraggedPart(part), move |_, _, _, cx| cx.new(|_| Shadow(shown.clone())))
            .drag_over::<DraggedPart>(|style, _, _, _| style.bg(faded(highlight_color(), 0x40)))
            .on_drop(cx.listener(move |this, dragged: &DraggedPart, _, cx| {
                cx.stop_propagation();
                let moved = dragged.0;
                this.change_style(|style| style.parts.place(moved, side, Some(part)), cx);
            }))
    }
}
