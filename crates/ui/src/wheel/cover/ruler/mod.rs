mod drawing;
pub mod measure;
mod strip;

use crate::main_window::MainWindow;
use gpui::*;
use drawing::{Look, drawn, local};
use measure::{Measure, RulerMode, Spot, Writer, area_between, gaps, space_at, straightened};
use super::super::ToolOptions;
use super::super::control::native_window;
use super::{full_screen, near, tag};
use yncorkit_platform::elements::{Area, Finder};
use yncorkit_platform::screen::Capture;
use yncorkit_platform::shortcut::ScreenPoint;

const MOST_KEPT: usize = 40;
const LABEL: (f32, f32) = (190., 34.);
const ROOM: f32 = 6.;

pub struct RulerScreen {
    pub capture: Option<Capture>,
    pub corner: Spot,
    pub dots_per_inch: Option<f32>,
}

pub struct Ruler {
    main: Entity<MainWindow>,
    capture: Option<Capture>,
    corner: Spot,
    dots_per_inch: Option<f32>,
    finder: Option<Finder>,
    parts: Vec<Area>,
    level: usize,
    live: Option<Measure>,
    spots: Vec<Spot>,
    kept: Vec<Measure>,
    pointer: Option<Spot>,
    note: Option<SharedString>,
    focus: FocusHandle,
    _finding: Option<Task<()>>,
}

impl Ruler {
    pub fn new(
        screen: RulerScreen,
        main: Entity<MainWindow>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let (finder, _finding) = native_window(window).map(|native| find(native, cx)).unzip();
        Self {
            main,
            capture: screen.capture,
            corner: screen.corner,
            dots_per_inch: screen.dots_per_inch,
            finder,
            parts: Vec::new(),
            level: 0,
            live: None,
            spots: Vec::new(),
            kept: Vec::new(),
            pointer: None,
            note: None,
            focus,
            _finding,
        }
    }

    fn text(&self, name: &str, cx: &App) -> SharedString {
        self.main.read(cx).text(name)
    }

    fn mode(&self, cx: &App) -> RulerMode {
        self.main.read(cx).settings.tools.ruler_mode
    }

    fn change(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut ToolOptions)) {
        self.main.update(cx, |main, cx| main.change_tools(change, cx));
        cx.notify();
    }

    fn choose_mode(&mut self, mode: RulerMode, cx: &mut Context<Self>) {
        self.forget_live(cx);
        self.change(cx, |tools| tools.ruler_mode = mode);
    }

    fn forget_live(&mut self, cx: &mut Context<Self>) {
        (self.live, self.pointer) = (None, None);
        self.spots.clear();
        self.parts.clear();
        cx.notify();
    }

    fn found(&mut self, at: ScreenPoint, parts: Vec<Area>, cx: &mut Context<Self>) {
        let wanted = self.pointer.map(|spot| self.on_screen(spot));
        if self.mode(cx) != RulerMode::Auto || wanted != Some(at) {
            return;
        }
        let [left, top] = self.corner;
        let parts: Vec<_> = parts
            .into_iter()
            .map(|[x, y, width, height]| [x - left, y - top, width, height])
            .collect();
        if self.parts != parts {
            (self.parts, self.level) = (parts, 0);
        }
        self.show_part(cx);
    }

    fn show_part(&mut self, cx: &mut Context<Self>) {
        self.level = self.level.min(self.parts.len().saturating_sub(1));
        self.live = self.parts.iter().rev().nth(self.level).copied().map(Measure::Area);
        cx.notify();
    }

    fn on_screen(&self, spot: Spot) -> ScreenPoint {
        ScreenPoint { x: spot[0] + self.corner[0], y: spot[1] + self.corner[1] }
    }

    fn follow(&mut self, event: &MouseMoveEvent, window: &Window, cx: &mut Context<Self>) {
        let spot = spot_at(event.position, window);
        if self.pointer == Some(spot) {
            return;
        }
        self.pointer = Some(spot);
        self.note = None;
        match (self.mode(cx), self.spots.as_slice()) {
            (RulerMode::Auto, _) => {
                let at = self.on_screen(spot);
                if let Some(finder) = &self.finder {
                    finder.look(at);
                }
            }
            (RulerMode::Line, [from]) => {
                let is_straight = self.main.read(cx).settings.tools.ruler_straight;
                let is_straight = event.modifiers.shift != is_straight;
                let to = if is_straight { straightened(*from, spot) } else { spot };
                self.live = Some(Measure::Line(*from, to));
            }
            (RulerMode::Area, [from]) => self.live = Some(Measure::Area(area_between(*from, spot))),
            (RulerMode::Space, _) => {
                let space = self.capture.as_ref().and_then(|capture| space_at(capture, spot));
                self.live = space.map(|space| Measure::Space(spot, space));
            }
            (RulerMode::Angle, [first]) => self.live = Some(Measure::Line(*first, spot)),
            (RulerMode::Angle, [first, corner]) => {
                self.live = Some(Measure::Angle([*first, *corner, spot]));
            }
            _ => {}
        }
        cx.notify();
    }

    fn press(&mut self, event: &MouseDownEvent, window: &Window, cx: &mut Context<Self>) {
        let spot = spot_at(event.position, window);
        match self.mode(cx) {
            RulerMode::Auto | RulerMode::Space => self.keep(cx),
            RulerMode::Line | RulerMode::Area => (self.spots, self.live) = (vec![spot], None),
            RulerMode::Angle if self.spots.len() < 2 => {
                if self.spots.last() != Some(&spot) {
                    self.spots.push(spot);
                }
            }
            RulerMode::Angle => self.keep(cx),
        }
        cx.notify();
    }

    fn release(&mut self, cx: &mut Context<Self>) {
        if matches!(self.mode(cx), RulerMode::Line | RulerMode::Area) {
            self.keep(cx);
        }
    }

    fn keep(&mut self, cx: &mut Context<Self>) {
        self.spots.clear();
        if let Some(measure) = self.live.take().filter(|measure| !measure.is_empty()) {
            if self.kept.len() == MOST_KEPT {
                self.kept.remove(0);
            }
            if self.kept.last() != Some(&measure) {
                self.kept.push(measure);
            }
        }
        cx.notify();
    }

    fn undo(&mut self, cx: &mut Context<Self>) {
        self.kept.pop();
        cx.notify();
    }

    fn clear(&mut self, cx: &mut Context<Self>) {
        self.kept.clear();
        self.forget_live(cx);
    }

    fn copy(&mut self, cx: &mut Context<Self>) {
        let texts: Vec<_> = match (self.kept.as_slice(), &self.live) {
            ([], None) => return,
            ([], Some(live)) => vec![self.write(live, cx)],
            (kept, _) => kept.iter().map(|measure| self.write(measure, cx)).collect(),
        };
        cx.write_to_clipboard(ClipboardItem::new_string(texts.join("\n")));
        self.note = Some(self.text("wheel.copied", cx));
        cx.notify();
    }

    fn write(&self, measure: &Measure, cx: &App) -> String {
        let main = self.main.read(cx);
        let writer = Writer {
            unit: main.settings.tools.ruler_unit,
            dots_per_inch: self.dots_per_inch,
            decimal: &main.text("number.decimal"),
        };
        writer.write(measure)
    }

    fn turn_wheel(&mut self, event: &ScrollEvent, cx: &mut Context<Self>) {
        if self.mode(cx) == RulerMode::Auto {
            let is_up = event.delta.pixel_delta(px(20.)).y > px(0.);
            self.level = if is_up { self.level + 1 } else { self.level.saturating_sub(1) };
            self.show_part(cx);
        }
    }

    fn press_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let keys = &event.keystroke;
        let step = if keys.modifiers.shift { 10 } else { 1 };
        let way = match keys.key.as_str() {
            "left" => [-step, 0],
            "right" => [step, 0],
            "up" => [0, -step],
            "down" => [0, step],
            "c" if keys.modifiers.control => return self.copy(cx),
            "z" if keys.modifiers.control => return self.undo(cx),
            "backspace" => return self.undo(cx),
            "delete" => return self.clear(cx),
            key => {
                let place = key.parse::<usize>().ok().and_then(|key| key.checked_sub(1));
                if let Some(mode) = place.and_then(|place| RulerMode::ALL.get(place)) {
                    if *mode != RulerMode::Space || self.capture.is_some() {
                        self.choose_mode(*mode, cx);
                    }
                }
                return;
            }
        };
        if let Some(measure) = self.kept.last_mut() {
            measure.nudge(way);
            cx.notify();
        }
    }

    fn label(&self, measure: &Measure, window: &Window, cx: &App) -> Div {
        let text = tag(self.write(measure, cx).into()).whitespace_nowrap();
        let scale = window.scale_factor();
        let place = match *measure {
            Measure::Area([left, top, width, height]) => {
                return self.area_label([left, top, width, height], window).child(text);
            }
            Measure::Line(_, end) | Measure::Space(end, _) => end,
            Measure::Angle([_, corner, _]) => corner,
        };
        near(local(place, scale), LABEL.0, LABEL.1, window).child(text)
    }

    fn area_label(&self, [left, top, width, height]: Area, window: &Window) -> Div {
        let scale = window.scale_factor();
        let (screen, start) = (window.viewport_size(), local([left, top], scale));
        let end = local([left + width, top + height], scale);
        let tall = px(LABEL.1 + ROOM);
        let place = if end.y + tall <= screen.height {
            end.y + px(ROOM)
        } else if start.y >= tall {
            start.y - tall
        } else {
            end.y - tall
        };
        let last = (screen.width - px(LABEL.0)).max(px(0.));
        div().absolute().left(start.x.min(last).max(px(0.))).top(place)
    }

    fn gaps(&self) -> Vec<Measure> {
        let kept = self.kept.iter().rev().find_map(|measure| match measure {
            Measure::Area(area) => Some(*area),
            _ => None,
        });
        match (kept, self.live) {
            (Some(first), Some(Measure::Area(second))) if self.spots.is_empty() => gaps(first, second)
                .into_iter()
                .map(|(from, to)| Measure::Line(from, to))
                .collect(),
            _ => Vec::new(),
        }
    }
}

impl Render for Ruler {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let kept = self.kept.iter().map(|measure| (*measure, Look::Kept));
        let gaps = self.gaps().into_iter().map(|measure| (measure, Look::Gap));
        let live = self.live.iter().map(|measure| (*measure, Look::Live));
        let measures: Vec<_> = kept.chain(gaps).chain(live).collect();
        let labels: Vec<_> =
            measures.iter().map(|(measure, _)| self.label(measure, window, cx)).collect();
        let strip = self.strip(cx);
        full_screen(&self.focus)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event, window, cx| this.press(event, window, cx)),
            )
            .on_mouse_move(cx.listener(|this, event, window, cx| this.follow(event, window, cx)))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| this.release(cx)))
            .on_scroll(cx.listener(|this, event, _, cx| this.turn_wheel(event, cx)))
            .on_key_down(cx.listener(|this, event, _, cx| this.press_key(event, cx)))
            .child(drawn(measures))
            .children(labels)
            .child(strip)
    }
}

fn spot_at(at: Point<Pixels>, window: &Window) -> Spot {
    let scale = window.scale_factor();
    [at.x, at.y].map(|value| (f32::from(value).max(0.) * scale).round() as i32)
}

fn find(native: isize, cx: &mut Context<Ruler>) -> (Finder, Task<()>) {
    let (sender, receiver) = async_channel::unbounded();
    let finder = Finder::start(native, move |at, parts| {
        let _ = sender.try_send((at, parts));
    });
    let finding = cx.spawn(async move |this, cx| {
        while let Ok((at, parts)) = receiver.recv().await {
            if this.update(cx, |this, cx| this.found(at, parts, cx)).is_err() {
                return;
            }
        }
    });
    (finder, finding)
}
