use super::Bar;
use super::launch::Program;
use super::pieces::Spot;
use crate::style::icon;
use crate::taskbar::link::Wish;
use crate::taskbar::settings::{Link, Mark, Part, Pin, Side};
use crate::taskbar::skin::tinted;
use crate::taskbar::surface::Surface;
use gpui::prelude::*;
use gpui::*;
use std::f32::consts::FRAC_PI_2;
use std::sync::Arc;
use std::time::Duration;
use yncorkit_platform::bar::{Edge, WinKey, bring, open_hidden_icons};

const REACH: f32 = 2.6;
const MARK: f32 = 4.;
const MOST_APPS: usize = 24;
const APPS: usize = 1000;
const WINDOWS: usize = 2000;
const DRAG_WAIT: Duration = Duration::from_millis(500);

#[derive(Clone, Copy)]
pub struct DraggedPin(pub usize);

struct Ghost(Option<Arc<RenderImage>>, f32);

impl Render for Ghost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size(px(self.1)).opacity(0.8).children(self.0.clone().map(|picture| img(picture).size_full()))
    }
}

enum Face {
    Picture(Option<Arc<RenderImage>>),
    Icon(Svg),
    Group(Vec<Face>),
}

struct Cell {
    place: usize,
    name: SharedString,
    face: Face,
    windows: usize,
    is_front: bool,
}

pub fn growth_at(away: f32, growth: f32) -> f32 {
    if away.abs() >= REACH {
        return 1.;
    }
    1. + (growth - 1.) * (away / REACH * FRAC_PI_2).cos().powi(2)
}

impl Bar {
    pub fn pins(&mut self, made: &Surface, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let pins = self.look.settings.pins.clone();
        let cells: Vec<_> = pins.iter().enumerate().map(|(place, pin)| self.pin_cell(place, pin, made, cx)).collect();
        cells.into_iter().map(|cell| self.cell(cell, made, cx)).collect()
    }

    pub fn windows_apps(&mut self, made: &Surface, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let links = self.windows_pins.clone();
        let pins = links.into_iter().enumerate();
        let cells: Vec<_> = pins.map(|(place, link)| self.link_cell(WINDOWS + place, &link, made, cx)).collect();
        let mut row: Vec<_> = cells.into_iter().map(|cell| self.cell(cell, made, cx)).collect();
        if !self.style().parts.has(Part::Apps) {
            row.extend(self.apps(made, cx));
        }
        row
    }

    pub fn windows_link(&self, place: usize) -> Option<Link> {
        self.windows_pins.get(place.checked_sub(WINDOWS)?).cloned()
    }

    pub fn apps(&mut self, made: &Surface, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let links: Vec<Link> = self.pinned_links();
        let programs = self.programs.clone();
        let free = programs.iter().filter(|program| !links.iter().any(|link| program.is_of(link)));
        let front = self.front();
        let side = self.style().shape.icon_side() * self.growth();
        let cells: Vec<_> = free
            .take(MOST_APPS)
            .map(|program| {
                let place = programs.iter().position(|known| known.stem == program.stem).unwrap_or_default();
                Cell {
                    place: APPS + place,
                    name: program.name().into(),
                    face: Face::Picture(self.picture(&program.path, side, cx)),
                    windows: program.windows.len(),
                    is_front: program.windows.iter().any(|running| running.window.handle == front),
                }
            })
            .collect();
        cells.into_iter().map(|cell| self.cell(cell, made, cx)).collect()
    }

    fn pinned_links(&self) -> Vec<Link> {
        let parts = &self.style().parts;
        let own = self.look.settings.pins.iter().filter(|_| parts.has(Part::Pins));
        let own = own.filter_map(|pin| if let Pin::Link(link) = pin { Some(link.clone()) } else { None });
        own.chain(self.windows_pins.iter().filter(|_| parts.has(Part::Windows)).cloned()).collect()
    }

    fn link_cell(&mut self, place: usize, link: &Link, made: &Surface, cx: &mut Context<Self>) -> Cell {
        let side = self.style().shape.icon_side() * self.growth();
        let ink = self.paint_of(Spot::Cell(place), made).ink;
        let front = self.front();
        let windows = self.program_of(link).map(|program| program.windows.as_slice()).unwrap_or_default();
        let (count, is_front) = (windows.len(), windows.iter().any(|running| running.window.handle == front));
        let face = self.face(link, side, ink, cx);
        Cell { place, name: link.name.clone().into(), face, windows: count, is_front }
    }

    fn pin_cell(&mut self, place: usize, pin: &Pin, made: &Surface, cx: &mut Context<Self>) -> Cell {
        let ink = self.paint_of(Spot::Cell(place), made).ink;
        let side = self.style().shape.icon_side() * self.growth();
        match pin {
            Pin::Tool(tool) => Cell {
                place,
                name: self.text(&format!("wheel.tool.{}", tool.name())),
                face: Face::Icon(tool.icon().text_color(rgb(ink))),
                windows: 0,
                is_front: false,
            },
            Pin::Link(link) => self.link_cell(place, link, made, cx),
            Pin::Group(group) => {
                let faces = group.links.iter().take(4).map(|link| self.face(link, side / 2.4, ink, cx)).collect();
                let face = if group.links.is_empty() {
                    Face::Icon(icon!("folder").text_color(rgb(ink)))
                } else {
                    Face::Group(faces)
                };
                Cell { place, name: group.name.clone().into(), face, windows: 0, is_front: false }
            }
        }
    }

    fn face(&mut self, link: &Link, side: f32, ink: u32, cx: &mut Context<Self>) -> Face {
        if link.is_site() {
            Face::Icon(icon!("globe").text_color(rgb(ink)))
        } else {
            Face::Picture(self.picture(&link.target, side, cx))
        }
    }

    fn growth_of(&self, place: usize) -> f32 {
        let growth = 1. + (self.growth() - 1.) * self.swell.now();
        let center = self.centers.iter().find(|(known, _)| *known == place).map(|(_, center)| *center);
        let (Some(pointer), Some(center)) = (self.pointer, center) else {
            return 1.;
        };
        let shape = &self.style().shape;
        let width = shape.icon_side() + shape.spacing as f32;
        growth_at(f32::from(pointer - center) / width, growth)
    }

    fn cell(&mut self, cell: Cell, made: &Surface, cx: &mut Context<Self>) -> AnyElement {
        let Cell { place, name, face, windows, is_front } = cell;
        let paint = self.paint_of(Spot::Cell(place), made);
        let (ink, accent) = (paint.ink, paint.accent);
        let shape = self.style().shape.clone();
        let grown = self.growth_of(place);
        let (rest, side) = (shape.icon_side(), shape.icon_side() * grown);
        let tall = shape.thickness as f32;
        let is_top = shape.edge == Edge::Top;
        let ghost = if let Face::Picture(picture) = &face { picture.clone() } else { None };
        let mark = (windows > 0 && shape.mark != Mark::None).then(|| {
            let width = match (shape.mark, is_front) {
                (Mark::Line, true) => rest * 0.66,
                (Mark::Line, false) => rest * 0.24,
                (_, true) => MARK * 2.4,
                _ => MARK,
            };
            let color = if is_front { rgb(accent) } else { tinted(ink, 0.6) };
            let mark = div().w(px(width)).h(px(MARK * 0.75)).rounded_full().bg(color);
            let row = div().absolute().left_0().right_0().flex().justify_center().child(mark);
            if is_top { row.top(px(1.5)) } else { row.bottom(px(1.5)) }
        });
        let inset = (tall - rest) / 2.;
        let drawn = div()
            .absolute()
            .left(px((rest + shape.spacing as f32) * grown / 2. - side / 2.))
            .size(px(side))
            .child(shown(face, side));
        let drawn = if is_top { drawn.top(px(inset)) } else { drawn.bottom(px(inset)) };
        let drawn = if grown > 1.02 { drawn.child(self.pieces.measure(0., None)) } else { drawn };
        let group = SharedString::from(format!("cell{place}"));
        let back = self.cover(is_front, ink).group_hover(group.clone(), move |style| style.bg(tinted(ink, 0.1)));
        let spot = self.is_clear().then(|| self.spots.measure(Spot::Cell(place)));
        let is_pin = place < APPS;
        let (hinted, shows_names) = (name.clone(), shape.names);
        let accent = tinted(accent, 0.5);
        let center = canvas(
            {
                let bar = cx.weak_entity();
                let is_known = self.centers.iter().any(|(known, _)| *known == place);
                move |area: Bounds<Pixels>, _: &mut Window, cx: &mut App| {
                    if !is_known {
                        let center = area.center().x;
                        cx.defer(move |cx| {
                            let _ = bar.update(cx, |bar, _| bar.centers.push((place, center)));
                        });
                    }
                }
            },
            |_, (), _, _| (),
        );
        div()
            .id(("cell", place))
            .role(Role::Button)
            .aria_label(name)
            .group(group)
            .relative()
            .flex_shrink_0()
            .w(px((rest + shape.spacing as f32) * grown))
            .h(px(tall))
            .cursor_pointer()
            .child(center.absolute().inset_0().size_full())
            .children(spot)
            .child(back)
            .child(drawn)
            .children(mark)
            .on_hover(cx.listener(move |this, is_over: &bool, window, cx| {
                if *is_over && shows_names {
                    this.hint = Some((hinted.clone(), window.mouse_position().x));
                } else if this.hint.as_ref().is_some_and(|(name, _)| *name == hinted) {
                    this.hint = None;
                }
                cx.notify();
            }))
            .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                this.menu_at = event.position().x;
                this.press_cell(place, event.modifiers(), cx);
            }))
            .on_aux_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                cx.stop_propagation();
                this.menu_at = event.position().x;
                if event.is_middle_click() {
                    this.press_middle(place, cx);
                } else if event.is_right_click() {
                    this.open_cell_menu(place, cx);
                }
            }))
            .on_drag_move(cx.listener(move |this, event: &DragMoveEvent<ExternalPaths>, _, cx| {
                this.drag_files(place, event.bounds.contains(&event.event.position), cx);
            }))
            .when(is_pin, |cell| {
                cell.on_drag(DraggedPin(place), move |_, _, _, cx| cx.new(|_| Ghost(ghost.clone(), rest)))
                    .drag_over::<DraggedPin>(move |style, _, _, _| style.bg(accent))
                    .on_drop(cx.listener(move |this, dragged: &DraggedPin, window, cx| {
                        this.drop_pin(dragged.0, place, window.modifiers().control, cx);
                    }))
            })
            .into_any_element()
    }

    fn drop_pin(&mut self, from: usize, to: usize, joins: bool, cx: &mut Context<Self>) {
        let pins = &self.look.settings.pins;
        let is_group = matches!(pins.get(to), Some(Pin::Group(_)));
        let is_link = matches!(pins.get(from), Some(Pin::Link(_)));
        if from != to {
            let wish = if is_link && (is_group || joins) { Wish::Join { from, to } } else { Wish::Move { from, to } };
            self.wish(wish);
            self.centers.clear();
        }
        cx.notify();
    }

    fn app_at(&self, place: usize) -> Option<Program> {
        self.programs.get(place.checked_sub(APPS)?).cloned()
    }

    fn drag_files(&mut self, place: usize, is_over: bool, cx: &mut Context<Self>) {
        let is_known = self.over.as_ref().is_some_and(|(known, _)| *known == place);
        if is_known && !is_over {
            self.over = None;
        }
        if is_known || !is_over {
            return;
        }
        let wait = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(DRAG_WAIT).await;
            let _ = this.update(cx, |this, cx| {
                let program = this.program_at(place).filter(|_| cx.has_active_drag());
                if let Some(running) = program.as_ref().and_then(|program| program.windows.first()) {
                    bring(running.window.handle);
                }
            });
        });
        self.over = Some((place, wait));
    }

    fn press_cell(&mut self, place: usize, keys: Modifiers, cx: &mut Context<Self>) {
        let is_same = self.menu_of.take() == Some(place);
        if self.close_menu(cx) && is_same {
            return;
        }
        self.menu_of = Some(place);
        let opens_new = keys.shift;
        if opens_new && keys.control && let Some(link) = self.link_at(place).filter(|link| !link.is_site() && !link.is_app()) {
            return self.open_raised(&link, cx);
        }
        if keys.control && !opens_new && let Some(program) = self.program_at(place) {
            return self.show_next(&program);
        }
        if let Some(program) = self.app_at(place) {
            return match self.link_at(place).filter(|_| opens_new) {
                Some(link) => self.open_link(&link, cx),
                None => self.press_program(&program, cx),
            };
        }
        if let Some(link) = self.windows_link(place) {
            return if opens_new { self.open_link(&link, cx) } else { self.open_or_show(&link, cx) };
        }
        match self.look.settings.pins.get(place).cloned() {
            Some(Pin::Tool(tool)) => self.wish(Wish::Tool(tool)),
            Some(Pin::Link(link)) if opens_new => self.open_link(&link, cx),
            Some(Pin::Link(link)) => self.open_or_show(&link, cx),
            Some(Pin::Group(_)) => {
                let rows = self.group_rows(place, cx);
                self.open_menu(rows, self.menu_at, cx);
            }
            None => {}
        }
    }

    fn numbered(&self) -> Vec<usize> {
        let parts = &self.style().parts;
        let links = self.pinned_links();
        let free = self.programs.iter().enumerate().filter(|(_, program)| !links.iter().any(|link| program.is_of(link)));
        let apps: Vec<_> = free.take(MOST_APPS).map(|(place, _)| APPS + place).collect();
        let of = |part: &Part| match part {
            Part::Pins => (0..self.look.settings.pins.len()).collect(),
            Part::Apps => apps.clone(),
            Part::Windows => {
                let pins = (0..self.windows_pins.len()).map(|place| WINDOWS + place);
                let rest = if parts.has(Part::Apps) { Vec::new() } else { apps.clone() };
                pins.chain(rest).collect()
            }
            _ => Vec::new(),
        };
        Side::ALL.iter().flat_map(|side| parts.of(*side)).flat_map(of).collect()
    }

    pub fn take_key(&mut self, key: WinKey, cx: &mut Context<Self>) {
        match key {
            WinKey::Icons => cx.background_spawn(async { open_hidden_icons() }).detach(),
            WinKey::Apps => {
                self.menu_at = self.middle();
                let rows = self.every_app_rows(cx);
                self.open_menu(rows, self.menu_at, cx);
            }
            WinKey::App { place, opens_new } => {
                let Some(place) = self.numbered().get(place).copied() else {
                    return;
                };
                let known = self.centers.iter().find(|(known, _)| *known == place).map(|(_, center)| *center);
                self.menu_at = known.unwrap_or_else(|| self.middle());
                self.close_menu(cx);
                match self.program_at(place).filter(|program| !opens_new && program.windows.len() > 1) {
                    Some(program) => self.show_next(&program),
                    None => self.press_cell(place, Modifiers { shift: opens_new, ..Modifiers::default() }, cx),
                }
            }
        }
    }

    fn middle(&self) -> Pixels {
        self.state.as_ref().map_or(px(0.), |state| px(state.shelf.width as f32 / state.scale / 2.))
    }

    fn link_at(&self, place: usize) -> Option<Link> {
        let own = || match self.look.settings.pins.get(place) {
            Some(Pin::Link(link)) => Some(link.clone()),
            _ => None,
        };
        let app = || Some(Link { target: self.app_at(place)?.path, ..Link::default() });
        app().or_else(|| self.windows_link(place)).or_else(own)
    }

    fn program_at(&self, place: usize) -> Option<Program> {
        self.app_at(place).or_else(|| self.program_of(&self.link_at(place)?).cloned())
    }

    fn show_next(&mut self, program: &Program) {
        let front = self.front();
        let shown = program.windows.iter().position(|running| running.window.handle == front);
        let next = shown.map_or(0, |shown| (shown + 1) % program.windows.len());
        self.show_window(program.windows[next].window.handle);
    }

    fn press_program(&mut self, program: &Program, cx: &mut Context<Self>) {
        match program.windows.as_slice() {
            [only] => self.press_window(only.window.handle),
            _ => self.show_program(program, cx),
        }
    }

    pub fn show_program(&mut self, program: &Program, cx: &mut Context<Self>) {
        if let [only] = program.windows.as_slice() {
            return self.show_window(only.window.handle);
        }
        let rows = self.window_rows(program, cx);
        self.open_menu(rows, self.menu_at, cx);
    }

    fn press_middle(&mut self, place: usize, cx: &mut Context<Self>) {
        let closes = self.style().behavior.middle_closes;
        if let Some(link) = self.link_at(place) {
            match self.program_at(place).filter(|_| closes) {
                Some(program) => self.close_windows(&program),
                None => self.open_link(&link, cx),
            }
        }
    }

    fn open_cell_menu(&mut self, place: usize, cx: &mut Context<Self>) {
        self.menu_of = None;
        let rows = match (self.app_at(place), self.windows_link(place)) {
            (Some(program), _) => self.app_rows(&program, cx),
            (_, Some(link)) => self.windows_rows(&link, cx),
            _ => self.pin_rows(place, cx),
        };
        self.open_menu(rows, self.menu_at, cx);
    }
}

fn shown(face: Face, side: f32) -> AnyElement {
    match face {
        Face::Picture(Some(picture)) => img(picture).size(px(side)).into_any_element(),
        Face::Picture(None) => div().size(px(side)).into_any_element(),
        Face::Icon(icon) => {
            let icon = icon.size(px(side * 0.72));
            div().size(px(side)).flex().items_center().justify_center().child(icon).into_any_element()
        }
        Face::Group(faces) => div()
            .size(px(side))
            .flex()
            .flex_wrap()
            .content_center()
            .justify_center()
            .gap(px(side * 0.06))
            .rounded(px(side * 0.24))
            .bg(tinted(0x808080, 0.28))
            .children(faces.into_iter().map(|face| shown(face, side * 0.4)))
            .into_any_element(),
    }
}

#[cfg(test)]
mod tests {
    use super::growth_at;

    #[test]
    fn icons_grow_only_near_the_pointer() {
        assert_eq!(growth_at(0., 1.6), 1.6);
        assert!(growth_at(1., 1.6) < 1.6 && growth_at(1., 1.6) > growth_at(2., 1.6));
        assert_eq!((growth_at(3., 1.6), growth_at(-3., 1.6)), (1., 1.));
        assert_eq!(growth_at(1., 1.6), growth_at(-1., 1.6));
    }
}
