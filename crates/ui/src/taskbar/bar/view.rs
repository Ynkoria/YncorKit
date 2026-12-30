use super::Bar;
use super::parts::{DESKTOP_WIDTH, desktop_corner};
use crate::style::*;
use crate::taskbar::link::Wish;
use crate::taskbar::settings::{Align, Part, Place, Shape, Side};
use crate::taskbar::skin::{Skin, tinted};
use crate::taskbar::surface::{Around, Surface, part_of, surface};
use crate::taskbar::zones::zones;
use gpui::prelude::*;
use gpui::*;
use yncorkit_platform::bar::{Edge, Front};

const LEAST_PAD: f32 = 4.;
const ISLANDS: f32 = 12.;
const SEPARATOR: f32 = 0.5;
const HINT_AWAY: f32 = 6.;
const HINT_HEIGHT: f32 = 26.;

impl Bar {
    fn surface_of(&mut self, pill: usize, width: Pixels) -> Surface {
        let piece = self.pieces.all().into_iter().find(|piece| piece.pill == Some(pill));
        let part = |at: Pixels| if width > px(1.) { at / width } else { 0. };
        let (from, to) = piece.map_or((0., 1.), |piece| (part(piece.area.left()), part(piece.area.right())));
        let tones = part_of(&self.tones, from, to);
        let front = self.state.as_ref().map_or(Front::Window, |state| state.front);
        let scale = self.state.as_ref().map_or(1., |state| state.scale);
        let around = Around {
            front,
            tones: &tones,
            zones: &zones(&self.regions, scale),
            windows: self.facts.windows,
            last_ink: self.inks[pill],
            is_lifted: self.state.as_ref().is_some_and(|state| state.is_lifted),
            is_plain: self.is_plain,
        };
        let made = surface(&self.style().color, &around);
        self.inks[pill] = made.ink;
        made
    }

    fn side(&mut self, side: Side, made: &Surface, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let parts = self.style().parts.of(side).clone();
        let shown = parts.into_iter().filter_map(|part| Some((part, self.part(part, made, cx)?)));
        let shown: Vec<_> = shown.collect();
        let has_lines = self.style().shape.separators;
        let mut row = Vec::new();
        for (place, (part, element)) in shown.into_iter().enumerate() {
            let is_numbers = !matches!(part, Part::Pins | Part::Windows | Part::Media | Part::Music);
            if place > 0 && has_lines && is_numbers {
                row.push(separator(made.ink));
            }
            row.push(element);
        }
        row
    }

    fn pill(&self, pill: usize, made: Surface) -> Div {
        let shape = &self.style().shape;
        let corner = shape.corner_radius();
        let skin = Skin { corner, is_top: shape.edge == Edge::Top };
        let behind = (self.style().music.place == Place::Behind && self.shows_music() && pill == 0)
            .then(|| {
                let music = self.music.as_ref()?;
                let style = &self.style().music;
                let layer = div().absolute().inset_0().opacity(style.opacity as f32 / 100.);
                Some(layer.child(music.canvas(style, self.kind)))
            })
            .flatten();
        let back = canvas(|_, _, _| (), move |area, (), window, _| skin.paint(&made, area, window));
        div()
            .relative()
            .flex()
            .items_center()
            .h(px(shape.thickness as f32))
            .child(back.absolute().inset_0().size_full())
            .children(behind)
            .child(self.pieces.measure(corner, Some(pill)))
    }

    fn content(&mut self, width: Pixels, cx: &mut Context<Self>) -> Vec<Div> {
        let shape = self.style().shape.clone();
        let space = px(shape.part_gap as f32);
        let pad = LEAST_PAD.max(shape.part_gap as f32).max(shape.corner_radius() * 0.6);
        if shape.shape == Shape::Islands {
            let mut pills = Vec::new();
            for (pill, side) in Side::ALL.iter().enumerate() {
                let made = self.surface_of(pill, width);
                let row = self.side(*side, &made, cx);
                let island = (!row.is_empty()).then(|| {
                    self.pill(pill, made).flex_shrink_0().gap(space).px(px(pad)).children(row)
                });
                let place = div().flex().min_w_0().children(island);
                pills.push(match side {
                    Side::Left => place.flex_1(),
                    Side::Middle => place.flex_shrink_0(),
                    Side::Right => place.flex_1().justify_end(),
                });
            }
            return pills;
        }
        let made = self.surface_of(0, width);
        let ink = made.ink;
        let [left, middle, right] =
            [Side::Left, Side::Middle, Side::Right].map(|side| self.side(side, &made, cx));
        let is_wide = shape.shape == Shape::Strip || shape.shape == Shape::Island && shape.fills_width;
        let pill = self.pill(0, made).px(px(pad));
        let group = |row: Vec<AnyElement>| div().flex().items_center().min_w_0().gap(space).children(row);
        if is_wide {
            let ends = shape.shape == Shape::Strip && !self.style().parts.has(Part::Desktop);
            return vec![
                pill.w_full()
                    .when(ends, |pill| pill.pr(px(pad + DESKTOP_WIDTH - LEAST_PAD)))
                    .gap(space)
                    .child(group(left).flex_1())
                    .child(group(middle).flex_shrink_0())
                    .child(group(right).flex_1().justify_end())
                    .children(ends.then(|| desktop_corner(ink))),
            ];
        }
        let mut row = Vec::new();
        for side in [left, middle, right].into_iter().filter(|side| !side.is_empty()) {
            if !row.is_empty() && shape.separators {
                row.push(separator(ink));
            }
            row.extend(side);
        }
        if row.is_empty() {
            row.push(icon!("logo-small").size(px(shape.icon_side())).text_color(rgb(ink)).into_any_element());
        }
        vec![pill.flex_shrink_0().gap(space).children(row)]
    }

    fn bubble(&self, width: Pixels) -> Option<Div> {
        let (text, at) = match (&self.note, &self.hint) {
            (Some(note), _) => (note.clone(), self.menu_at),
            (_, Some((text, at))) if self.menu.is_none() && !text.is_empty() => (text.clone(), *at),
            _ => return None,
        };
        let shape = &self.style().shape;
        let away = px(shape.space() + HINT_AWAY + shape.icon_side() * (self.growth() - 1.) * self.swell.now());
        let bubble = div()
            .relative()
            .flex()
            .items_center()
            .h(px(HINT_HEIGHT))
            .max_w(px(420.))
            .px(px(10.))
            .rounded(px(HINT_HEIGHT / 2.))
            .border_1()
            .border_color(line_color())
            .bg(rgb(surface_color()))
            .text_size(font_size(12.))
            .text_color(rgb(text_color()))
            .child(self.pieces.measure(HINT_HEIGHT / 2., None))
            .child(div().min_w_0().truncate().child(text));
        let half = px(230.);
        let left = (at - half).max(px(6.)).min((width - half * 2. - px(6.)).max(px(6.)));
        let shift = (at - left - half) * 2.;
        let row = div()
            .absolute()
            .left(left)
            .w(half * 2.)
            .flex()
            .justify_center()
            .when(shift > px(0.), |row| row.pl(shift))
            .when(shift < px(0.), |row| row.pr(-shift))
            .child(bubble);
        Some(if shape.edge == Edge::Top { row.top(away) } else { row.bottom(away) })
    }
}

fn separator(ink: u32) -> AnyElement {
    let line = div().flex_shrink_0().w(px(1.)).h(relative(SEPARATOR)).min_h(px(14.));
    line.bg(tinted(ink, 0.18)).into_any_element()
}

impl Render for Bar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.reveal.is_moving() || self.swell.is_moving() {
            window.request_animation_frame();
        }
        let width = window.viewport_size().width;
        let shape = self.style().shape.clone();
        let pills = self.content(width, cx);
        let is_top = shape.edge == Edge::Top;
        let gap = if shape.floats() { shape.gap as f32 } else { 0. };
        let hidden = px((1. - self.reveal.now()) * (shape.space() + 2.));
        let row = div()
            .absolute()
            .left_0()
            .right_0()
            .h(px(shape.space()))
            .flex()
            .items_center()
            .gap(px(ISLANDS))
            .px(px(gap))
            .children(pills);
        let row = if is_top { row.top(-hidden) } else { row.bottom(-hidden) };
        let row = match shape.align {
            Align::Start => row.justify_start(),
            Align::Center => row.justify_center(),
            Align::End => row.justify_end(),
        };
        let start = {
            let pieces = self.pieces.clone();
            canvas(move |_, _, _| pieces.clear(), |_, (), _, _| ()).absolute().size_0()
        };
        let end = {
            let bar = cx.weak_entity();
            let measured = move |_: Bounds<Pixels>, _: &mut Window, cx: &mut App| {
                cx.defer(move |cx| {
                    let _ = bar.update(cx, |bar, cx| bar.measured(cx));
                });
            };
            canvas(measured, |_, (), _, _| ()).absolute().size_0()
        };
        let grows = self.growth() > 1.;
        div()
            .id("bar")
            .relative()
            .size_full()
            .font(app_font())
            .child(start)
            .child(row)
            .children(self.bubble(width))
            .child(end)
            .on_hover(cx.listener(|this, is_over: &bool, _, cx| this.hover(*is_over, cx)))
            .when(grows, |bar| {
                bar.on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                    this.pointer = Some(event.position.x);
                    cx.notify();
                }))
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.menu.is_none() {
                        this.look_again();
                    }
                    cx.notify();
                }),
            )
            .on_aux_click(cx.listener(|this, event: &ClickEvent, _, cx| {
                if event.is_right_click() {
                    this.menu_at = event.position().x;
                    let rows = this.bar_rows();
                    this.open_menu(rows, this.menu_at, cx);
                }
            }))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _, _| {
                let paths = paths.paths().iter().map(|path| path.to_string_lossy().into_owned());
                this.wish(Wish::Pin(paths.collect()));
            }))
    }
}
