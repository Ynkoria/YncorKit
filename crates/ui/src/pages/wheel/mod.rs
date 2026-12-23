mod look;
mod options;
mod tools;

use crate::main_window::{HEADER_HEIGHT, MENU_WIDTH, MainWindow, TITLE_HEIGHT};
use crate::style::*;
use crate::wheel::{Face, MARGIN, RING, Shape};
use gpui::prelude::*;
use gpui::*;

const SIDE: f32 = 28.;
const TOP: f32 = TITLE_HEIGHT + HEADER_HEIGHT;
const CARD_HEIGHT: f32 = 112.;
const TOOLS_WIDTH: f32 = 248.;
const BIG_RING: f32 = 1.7;
const MOST_GROWTH: f32 = 0.14;

struct Place {
    x: f32,
    y: f32,
    ring: f32,
}

impl Place {
    fn choose(window: &Window) -> Self {
        let size = window.viewport_size();
        let (width, height) = (f32::from(size.width), f32::from(size.height));
        let room = height - TOP - SIDE - CARD_HEIGHT;
        let free = width - TOOLS_WIDTH - 2. * SIDE - MENU_WIDTH;
        let ring = (room * 0.427).min(free / 2. - 8.).clamp(110., 330.);
        let farthest = width - TOOLS_WIDTH - SIDE - 14. - ring;
        Self {
            x: (width / 2.).min(farthest) - MENU_WIDTH,
            y: room * 0.504,
            ring,
        }
    }
}

impl MainWindow {
    pub fn wheel_page(
        &self,
        area: Stateful<Div>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let place = Place::choose(window);
        let color = glow_color();
        let cards = div()
            .absolute()
            .left(px(23.))
            .right(px(SIDE))
            .bottom(px(SIDE))
            .h(px(CARD_HEIGHT))
            .flex()
            .gap(px(17.))
            .child(self.tool_options(cx))
            .child(self.wheel_look(cx));
        let heading = div()
            .absolute()
            .left(px(SIDE))
            .top(px(35.))
            .child(
                title(14.5, self.text("wheel.preview"))
                    .text_color(rgb(tinted(0xdfb0a7)))
                    .whitespace_nowrap(),
            )
            .child(muted(13.5).child(self.text("wheel.preview_hint")))
            .child(self.wheel_size(cx).mt(px(16.)))
            .children(self.wheel_notice());
        area.p_0()
            .relative()
            .overflow_hidden()
            .child(big_ring(&place, color))
            .child(self.wheel_preview(&place, cx))
            .child(heading)
            .child(
                self.wheel_tools(cx)
                    .absolute()
                    .top(px(29.))
                    .right(px(SIDE))
                    .bottom(px(SIDE + CARD_HEIGHT + 29.))
                    .w(px(TOOLS_WIDTH)),
            )
            .child(cards)
    }

    fn wheel_notice(&self) -> Option<Div> {
        let text = if let Some(shortcut) = self.wheel.taken {
            let text = self.text("wheel.shortcut_taken");
            text.replace("{shortcut}", &shortcut.text()).into()
        } else if !self.settings.wheel.enabled {
            self.text("wheel.turned_off")
        } else {
            return None;
        };
        Some(
            div()
                .mt(px(8.))
                .w(px(190.))
                .text_size(font_size(12.5))
                .text_color(rgb(alert_color()))
                .child(text),
        )
    }

    fn wheel_preview(&self, place: &Place, cx: &mut Context<Self>) -> Div {
        let draft = &self.wheel.draft;
        let labels: Vec<_> = draft
            .slices
            .iter()
            .map(|tool| self.text(&format!("wheel.tool.{}", tool.name())))
            .collect();
        let radius = place.ring / RING * shown_size(draft.size);
        let face = Face {
            settings: draft,
            labels: &labels,
            highlighted: Some(self.wheel.slice),
            radius,
            progress: 1.,
        };
        let shape = Shape {
            count: draft.slices.len(),
            radius,
        };
        let half = radius * 0.23;
        let middle = radius + MARGIN;
        let targets = (0..shape.count).map(|slice| {
            let (x, y) = shape.label_position(slice);
            div()
                .id(("slice", slice))
                .role(Role::Button)
                .aria_label(labels[slice].clone())
                .tab_index(0)
                .absolute()
                .left(px(middle + x - half))
                .top(px(middle + y - half))
                .size(px(2. * half))
                .rounded(corner_size(8.))
                .border_1()
                .border_color(transparent_black())
                .cursor_pointer()
                .focus_visible(|style| style.border_color(rgb(text_color())))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.wheel.slice = slice;
                    cx.notify();
                }))
        });
        div()
            .absolute()
            .left(px(place.x - middle))
            .top(px(place.y - middle))
            .child(face.view().children(targets))
    }
}

fn shown_size(size: usize) -> f32 {
    let size = size as f32 / 100.;
    if size > 1. { 1. + (size - 1.) * MOST_GROWTH } else { size }
}

fn big_ring(place: &Place, color: u32) -> impl IntoElement {
    let (middle, radius) = (point(px(place.x), px(place.y)), place.ring * BIG_RING);
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            side_arcs(bounds.origin + middle, radius, 0.86, color, window);
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}
