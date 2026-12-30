mod look;
mod opening;
mod options;
mod tools;

use super::developer::Ghost;
use crate::main_window::{HEADER_HEIGHT, MENU_WIDTH, MainWindow, TITLE_HEIGHT};
use crate::style::*;
use crate::wheel::{Face, Moment, RING, Shape, margin};
use gpui::prelude::*;
use gpui::*;

const SIDE: f32 = 28.;
const TOP: f32 = TITLE_HEIGHT + HEADER_HEIGHT;
const CARD_HEIGHT: f32 = 152.;
const EDGE: f32 = 30.;
const TOOLS_PART: f32 = 0.2275;
const BIG_RING: f32 = 1.8;
const RING_EDGE: f32 = 14.;
const PAST_EDGE: f32 = 60.;
const MOST_GROWTH: f32 = 0.14;

#[derive(Clone, Copy)]
struct DraggedSlice(usize);

struct Place {
    x: f32,
    y: f32,
    ring: f32,
    big_ring: f32,
    tools: f32,
}

impl Place {
    fn choose(window: &Window) -> Self {
        let size = window.viewport_size();
        let (width, height) = (f32::from(size.width) - MENU_WIDTH, f32::from(size.height));
        let room = height - TOP - SIDE - CARD_HEIGHT;
        let tools = ((width - 2. * SIDE) * TOOLS_PART).clamp(190., 248.);
        let half = width / 2. - SIDE - tools - RING_EDGE;
        let ring = (room * 0.39).min(half * 0.8).clamp(110., 330.);
        Self {
            x: width / 2.,
            y: room / 2.,
            ring,
            big_ring: (ring * BIG_RING).min(half),
            tools,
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
            .left(px(SIDE))
            .right(px(SIDE))
            .bottom(px(SIDE))
            .h(px(CARD_HEIGHT))
            .flex()
            .gap(px(17.))
            .child(self.tool_options(cx))
            .child(self.wheel_look(window, cx));
        let side = |tools: Div| {
            tools
                .absolute()
                .top(px(EDGE))
                .bottom(px(SIDE + CARD_HEIGHT + EDGE))
                .w(px(place.tools))
        };
        area.p_0()
            .relative()
            .overflow_hidden()
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .bottom(px(SIDE + CARD_HEIGHT))
                    .overflow_hidden()
                    .child(big_ring(&place, color)),
            )
            .child(self.wheel_preview(&place, window, cx))
            .children(self.wheel_notice(&place))
            .child(side(self.app_tools(cx)).left(px(SIDE)))
            .child(side(self.wheel_tools(cx)).right(px(SIDE)))
            .child(cards)
    }

    fn wheel_notice(&self, place: &Place) -> Option<Div> {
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
                .absolute()
                .top(px(8.))
                .left(px(SIDE + place.tools + RING_EDGE))
                .right(px(SIDE + place.tools + RING_EDGE))
                .text_center()
                .truncate()
                .text_size(font_size(12.5))
                .text_color(rgb(alert_color()))
                .child(text),
        )
    }

    fn wheel_preview(&self, place: &Place, window: &Window, cx: &mut Context<Self>) -> Div {
        let draft = &self.wheel.draft;
        let labels: Vec<_> = draft
            .slices
            .iter()
            .map(|tool| self.text(&format!("wheel.tool.{}", tool.name())))
            .collect();
        let radius = place.ring / RING * shown_size(draft.size);
        let moment = self.wheel.played_at.map_or(Moment::OPEN, |started| {
            let motion = draft.motion.unwrap_or(self.theme.draft.motion);
            Moment::of(draft.opening, motion, started, window)
        });
        let highlighted = moment.is_over().then_some(self.wheel.slice);
        let face = Face {
            settings: draft,
            labels: &labels,
            highlighted,
            radius,
            moment,
        };
        let shape = Shape {
            count: draft.slices.len(),
            radius,
            center: draft.center_scale(),
        };
        let half = radius * 0.23;
        let middle = radius + margin(radius);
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
                .when(self.wheel.ordering, |target| {
                    let name = labels[slice].clone();
                    target
                        .border_color(faded(highlight_color(), 0x90))
                        .border_dashed()
                        .cursor_grab()
                        .drag_over::<DraggedSlice>(|style, _, _, _| style.bg(shade(0x24)))
                        .on_drag(DraggedSlice(slice), move |_, _, _, cx| {
                            cx.new(|_| Ghost::new(name.clone(), accent_color()))
                        })
                        .on_drop(cx.listener(move |this, dragged: &DraggedSlice, _, cx| {
                            this.swap_slices(dragged.0, slice, cx);
                        }))
                })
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
    let (middle, radius) = (point(px(place.x), px(place.y)), place.big_ring);
    canvas(
        |_, _, _| (),
        move |bounds, _, window, cx| {
            let height = f32::from(bounds.size.height) / 2. + PAST_EDGE;
            side_arcs(bounds.origin + middle, radius, height.min(radius), color, window, cx);
        },
    )
    .size_full()
}
