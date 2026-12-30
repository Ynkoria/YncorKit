use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::Ruler;
use super::measure::{RulerMode, RulerUnit};

const TICK: f32 = 8.;
const TICKS: [f32; 3] = [12., 8., 5.];

fn picture(mode: RulerMode) -> Svg {
    match mode {
        RulerMode::Auto => icon!("scan-part"),
        RulerMode::Line => icon!("ruler"),
        RulerMode::Area => icon!("area"),
        RulerMode::Space => icon!("space"),
        RulerMode::Angle => icon!("angle"),
    }
}

impl Ruler {
    pub fn strip(&self, cx: &mut Context<Self>) -> Div {
        let tools = &self.main.read(cx).settings.tools;
        let (mode, unit) = (tools.ruler_mode, tools.ruler_unit);
        let (is_straight, is_low) = (tools.ruler_straight, tools.ruler_low);
        let modes = RulerMode::ALL.map(|kind| self.mode_tile(kind, mode, cx));
        let units = self.dots_per_inch.is_some().then(|| {
            let parts = RulerUnit::ALL.map(|kind| {
                let color = highlight_color();
                let part = segment(("ruler_unit", kind as usize), None, kind.name().into(), kind == unit, color);
                part.on_click(cx.listener(move |this, _, _, cx| {
                    this.change(cx, |tools| tools.ruler_unit = kind);
                }))
            });
            segments().children(parts)
        });
        let straight = (mode == RulerMode::Line).then(|| {
            let text = self.text("wheel.option.straight", cx);
            chip("ruler_straight", text, is_straight).on_click(cx.listener(|this, _, _, cx| {
                this.change(cx, |tools| tools.ruler_straight ^= true);
            }))
        });
        let has_kept = !self.kept.is_empty();
        let copy = self.action("copy", icon!("clipboard"), true, cx, |this, _, cx| this.copy(cx));
        let undo = self.action("undo", icon!("undo"), has_kept, cx, |this, _, cx| this.undo(cx));
        let clear = self.action("clear", icon!("trash"), has_kept, cx, |this, _, cx| this.clear(cx));
        let side = if is_low { icon!("up") } else { icon!("down") };
        let side = self.action("side", side, true, cx, |this, _, cx| {
            this.change(cx, |tools| tools.ruler_low ^= true);
        });
        let close = self.action("close", icon!("close"), true, cx, |_, window, _| {
            window.remove_window();
        });
        let row = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(12.))
            .py(px(8.))
            .child(div().flex().gap(px(4.)).children(modes))
            .children(straight)
            .children(units)
            .child(divider())
            .child(div().flex().gap(px(2.)).child(copy).child(undo).child(clear))
            .child(divider())
            .child(div().flex().gap(px(2.)).child(side).child(close));
        let corner = corner_size(12.);
        let strip = div()
            .id("ruler_strip")
            .occlude()
            .cursor_default()
            .flex()
            .flex_col()
            .overflow_hidden()
            .border_1()
            .border_color(line_color())
            .bg(rgb(surface_color()))
            .shadow(glow(0x000000, 0x70, 18.))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_hover(cx.listener(|this, is_over: &bool, _, cx| {
                if *is_over {
                    this.forget_live(cx);
                }
            }));
        let strip = if is_low {
            strip.rounded_t(corner).child(ticks(true)).child(row)
        } else {
            strip.rounded_b(corner).child(row).child(ticks(false))
        };
        let hint = self.text(&format!("ruler.hint_{}", mode.name()), cx);
        let note = self.note.clone().unwrap_or(hint);
        let note = super::super::tag(note).text_size(font_size(12.));
        let column = div().absolute().left_0().right_0().flex().flex_col().items_center();
        if is_low {
            column.bottom_0().gap(px(8.)).child(note).child(strip)
        } else {
            column.top_0().gap(px(8.)).child(strip).child(note)
        }
    }

    fn mode_tile(
        &self,
        kind: RulerMode,
        used: RulerMode,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let is_used = kind == used;
        let is_ready = kind != RulerMode::Space || self.capture.is_some();
        let name = self.text(&format!("ruler.{}", kind.name()), cx);
        let color = if is_used { highlight_color() } else { muted_color() };
        div()
            .id(("ruler_mode", kind as usize))
            .role(Role::Button)
            .aria_label(name.clone())
            .flex()
            .flex_col()
            .items_center()
            .gap(px(3.))
            .min_w(px(74.))
            .px(px(10.))
            .py(px(6.))
            .rounded(corner_size(8.))
            .border_1()
            .border_color(if is_used { rgba((color << 8) | 0xa0) } else { rgba(0) })
            .when(is_used, |tile| tile.bg(chosen_color(color)))
            .child(picture(kind).size(px(18.)).text_color(rgb(color)))
            .child(
                div()
                    .text_size(font_size(11.5))
                    .text_color(rgb(if is_used { text_color() } else { muted_color() }))
                    .whitespace_nowrap()
                    .child(name),
            )
            .when(!is_ready, |tile| tile.opacity(0.4))
            .when(is_ready, |tile| {
                tile.cursor_pointer()
                    .hover(|style| style.bg(shade(0x14)))
                    .on_click(cx.listener(move |this, _, _, cx| this.choose_mode(kind, cx)))
            })
    }

    fn action(
        &self,
        name: &'static str,
        icon: Svg,
        is_ready: bool,
        cx: &mut Context<Self>,
        work: fn(&mut Self, &mut Window, &mut Context<Self>),
    ) -> Stateful<Div> {
        let text = self.text(&format!("ruler.{name}"), cx);
        let hinted = text.clone();
        div()
            .id(name)
            .role(Role::Button)
            .aria_label(text)
            .p(px(8.))
            .rounded(corner_size(7.))
            .tooltip(move |_, cx| hint(hinted.clone(), cx))
            .child(icon.size(px(16.)).text_color(rgb(text_color())))
            .when(!is_ready, |button| button.opacity(0.35))
            .when(is_ready, |button| {
                button
                    .cursor_pointer()
                    .hover(|style| style.bg(shade(0x1c)))
                    .on_click(cx.listener(move |this, _, window, cx| work(this, window, cx)))
            })
    }
}

fn divider() -> Div {
    div().w(px(1.)).h(px(30.)).bg(line_color())
}

fn ticks(is_below: bool) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let count = (f32::from(bounds.size.width) / TICK) as usize;
            for index in 1..count {
                let height = px(match index {
                    index if index.is_multiple_of(10) => TICKS[0],
                    index if index.is_multiple_of(5) => TICKS[1],
                    _ => TICKS[2],
                });
                let top = if is_below { bounds.top() } else { bounds.bottom() - height };
                let corner = point(bounds.left() + px(index as f32 * TICK), top);
                let tick = Bounds::new(corner, size(px(1.), height));
                window.paint_quad(fill(tick, faded(highlight_color(), 0x90)));
            }
        },
    )
    .w_full()
    .h(px(TICKS[0]))
}
