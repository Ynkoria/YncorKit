use super::bar::parts::start_sign;
use super::bar::pieces::{Spot, Spots};
use super::desk::{AWAY, label, monitor, player};
use super::palettes::{palette, wanted_tones};
use super::scene::{Scene, Step};
use super::settings::{
    Align, BarStyle, ColorStyle, Fill, Mark, Part, Pin, Place, Shape, Side, Special, Tint,
};
use super::skin::{Skin, tinted};
use super::surface::{Around, Surface, surface};
use super::visuals::Kind;
use super::wallpaper::{tone_at, wallpaper};
use super::zones::{Paint, Zone, paint_at};
use crate::style::*;
use crate::wheel::main_is_seen;
use gpui::prelude::*;
use gpui::*;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use yncorkit_audio::Example;
use yncorkit_platform::bar::{Edge, Front, WindowsLook, glow_of, windows_look};
use yncorkit_platform::overlay;
use yncorkit_platform::time::now;

const HEIGHT: f32 = 160.;
const ROOM: f32 = 76.;
const MOST_FACES: usize = 6;
const PIECES: usize = 12;
const FRAME: Duration = Duration::from_millis(33);
const REST: Duration = Duration::from_millis(900);
const CELLS: usize = 40;
const APPS: [u32; 4] = [0xf2b84b, 0x4f9fd9, 0x7fbf7a, 0xb48be0];
const WHOLE: Spot = Spot::Cell(usize::MAX);
const ISLANDS: f32 = 12.;
const LEAST_PAD: f32 = 4.;
const MOST_PINS: usize = 9;
const LONGEST_STEP: f32 = 0.1;
const STILL_STEPS: usize = 70;

#[derive(Clone, PartialEq)]
pub struct Labels {
    pub song: SharedString,
    pub live: SharedString,
    pub ground: SharedString,
    pub speed: String,
    pub percent: String,
}

pub type Faces = HashMap<String, Arc<RenderImage>>;

pub struct BarPreview {
    style: BarStyle,
    pins: Vec<Pin>,
    tried: Option<Kind>,
    labels: Labels,
    faces: Faces,
    minute: u16,
    scene: Scene,
    example: Example,
    windows: WindowsLook,
    spots: Spots,
    last: Instant,
    _play: Option<Task<()>>,
}

fn screen_tones() -> Vec<u32> {
    (0..CELLS).map(|cell| tone_at((cell as f32 + 0.5) / CELLS as f32)).collect()
}

fn screen_glow() -> Vec<u32> {
    let pixels: Vec<u8> = screen_tones().into_iter().flat_map(|tone| [tone as u8, (tone >> 8) as u8, (tone >> 16) as u8, 255]).collect();
    glow_of(&pixels, CELLS)
}

fn screen_zones(left: f32, width: f32) -> Vec<Zone> {
    let edge = |piece: usize| (left + width * piece as f32 / PIECES as f32).round();
    let zone = |piece: usize| {
        let color = tone_at((piece as f32 + 0.5) / PIECES as f32);
        Zone { from: edge(piece), to: edge(piece + 1), color }
    };
    (0..PIECES).map(zone).collect()
}

impl BarPreview {
    pub fn new(style: BarStyle, pins: Vec<Pin>, labels: Labels) -> Self {
        let scene = Scene::new(style.music.kind);
        let (example, last) = (Example::default(), Instant::now());
        let (windows, spots) = (windows_look(), Spots::default());
        Self { style, pins, tried: None, labels, faces: Faces::new(), minute: now().minute, scene, example, windows, spots, last, _play: None }
    }

    pub fn show(&mut self, style: BarStyle, pins: Vec<Pin>, labels: Labels, cx: &mut Context<Self>) {
        (self.style, self.pins, self.labels) = (style, pins, labels);
        self.windows = windows_look();
        cx.notify();
    }

    pub fn show_faces(&mut self, faces: Faces, cx: &mut Context<Self>) {
        self.faces = faces;
        cx.notify();
    }

    fn face(&self, pin: &Pin, side: f32) -> Option<AnyElement> {
        let Pin::Link(link) = pin else {
            return None;
        };
        let face = self.faces.get(&link.target)?.clone();
        Some(img(face).size(px(side)).flex_shrink_0().into_any_element())
    }

    pub fn try_kind(&mut self, kind: Option<Kind>, cx: &mut Context<Self>) {
        self.tried = kind;
        cx.notify();
    }

    fn has_music(&self) -> bool {
        self.tried.is_some() || self.style.parts.has(Part::Music) || self.style.music.place == Place::Behind
    }

    pub fn play(&mut self, is_on: bool, cx: &mut Context<Self>) {
        if !is_on {
            self._play = None;
            return;
        }
        if self._play.is_some() {
            return;
        }
        self._play = Some(cx.spawn(async move |this, cx| {
            loop {
                let is_moving = this.update(cx, |this, cx| {
                    let is_moving = this.has_music() && overlay::animations_enabled() && main_is_seen(cx);
                    if is_moving {
                        this.step();
                        cx.notify();
                    }
                    let minute = now().minute;
                    if this.minute != minute {
                        this.minute = minute;
                        cx.notify();
                    }
                    is_moving
                });
                let Ok(is_moving) = is_moving else {
                    return;
                };
                cx.background_executor().timer(if is_moving { FRAME } else { REST }).await;
            }
        }));
    }

    fn step(&mut self) {
        let passed = self.last.elapsed().as_secs_f32().min(LONGEST_STEP);
        self.last = Instant::now();
        let music = &self.style.music;
        let kind = self.tried.unwrap_or(music.kind);
        let manner = music.manner(kind, false);
        self.example.step(passed, &manner);
        let tones = wanted_tones(music, None, &screen_tones());
        let (variant, drift) = (music.variant_of(kind), music.color_pace());
        let step = Step { kind, variant, tones, passed: passed * music.pace(), drift, is_calm: manner.is_calm };
        self.scene.tell(self.labels.song.clone(), None);
        self.scene.step(self.example.sound(), step);
    }

    fn music(&self) -> impl IntoElement + use<> {
        let kind = self.tried.unwrap_or(self.style.music.kind);
        self.scene.canvas(self.example.sound(), self.style.music.variant_of(kind))
    }

    fn zones(&self) -> Vec<Zone> {
        let (from, to) = self.spots.place(WHOLE).unwrap_or_default();
        screen_zones(from, to - from)
    }

    fn surface(&self) -> Surface {
        let color = &self.style.color;
        let color = ColorStyle { on_filled: Special::Same, on_desktop: Special::Same, ..color.clone() };
        let tones = if color.fill == Fill::Ambience { screen_glow() } else { screen_tones() };
        let around = Around {
            front: Front::Window,
            tones: &tones,
            zones: &self.zones(),
            windows: self.windows,
            last_ink: 0,
            is_lifted: false,
            is_plain: false,
        };
        surface(&color, &around)
    }

    fn placed(&self, part: Part, surface: &Surface) -> Option<AnyElement> {
        let spot = Spot::Part(part);
        let Paint { ink, accent, plate } = paint_at(&self.style.color, surface, self.spots.place(spot), 0);
        let element = self.part(part, ink, accent)?;
        let is_drawn = matches!(part, Part::Pins | Part::Apps | Part::Windows | Part::Music);
        let plate = plate.filter(|_| !is_drawn).map(|color| div().absolute().inset_0().rounded(px(4.)).bg(rgb(color)));
        let placed = div().relative().flex().flex_shrink_0().items_center().children(plate).child(element);
        Some(placed.child(self.spots.measure(spot)).into_any_element())
    }

    fn part(&self, part: Part, ink: u32, accent: u32) -> Option<AnyElement> {
        let shape = &self.style.shape;
        let side = shape.icon_side();
        let tall = shape.thickness as f32;
        let wide = side + shape.spacing as f32;
        let boxed = |face: AnyElement| {
            div().flex().flex_shrink_0().items_center().justify_center().w(px(wide)).child(face).into_any_element()
        };
        let sign = |icon: Svg| boxed(icon.size(px(side * 0.86)).text_color(rgb(ink)).into_any_element());
        let small = |icon: Svg| icon.size(px(shape.sign_side())).text_color(rgb(ink)).flex_shrink_0();
        let tray = |icons: Vec<Svg>| {
            let icons = icons.into_iter().map(small);
            let side = shape.sign_side();
            div().flex().flex_shrink_0().gap(px(side * 0.75)).px(px(side * 0.5)).children(icons).into_any_element()
        };
        let words = |text: &str| {
            div()
                .text_size(font_size(shape.letter_size as f32))
                .when(shape.is_bold, |text| text.font_weight(FontWeight::MEDIUM))
                .text_color(rgb(ink))
                .whitespace_nowrap()
                .child(SharedString::from(text.to_owned()))
        };
        let row = || div().flex().flex_shrink_0().items_center().gap(px(5.));
        let number = |icon: Svg, text: &str| row().child(small(icon)).child(words(text));
        let percent = |icon: Svg, count: &str| number(icon, &self.labels.percent.replace("{count}", count));
        Some(match part {
            Part::Pins => {
                let gap = px(shape.spacing as f32);
                let pins = self.pins.iter().take(MOST_PINS).enumerate().map(|(place, pin)| {
                    let grown = if shape.grows { growth(place, shape.largest_growth()) } else { 1. };
                    if let Some(face) = self.face(pin, side * grown) {
                        return div().flex_shrink_0().mt(px(-side * (grown - 1.))).child(face);
                    }
                    let icon = match pin {
                        Pin::Tool(tool) => tool.icon(),
                        Pin::Link(link) if link.is_site() => icon!("globe"),
                        Pin::Link(_) => icon!("window"),
                        Pin::Group(_) => icon!("folder"),
                    };
                    let back = div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(side * grown))
                        .mt(px(-side * (grown - 1.)))
                        .rounded(px(side * grown * 0.24))
                        .bg(tinted(ink, 0.13))
                        .child(icon.size(px(side * grown * 0.62)).text_color(rgb(ink)));
                    back.flex_shrink_0()
                });
                row().gap(gap).children(pins).into_any_element()
            }
            Part::Apps | Part::Windows => {
                let faces: Vec<_> = self.pins.iter().filter_map(|pin| self.face(pin, side)).take(MOST_FACES).map(boxed).collect();
                let app = |color: u32| boxed(div().size(px(side * 0.88)).rounded(px(side * 0.2)).bg(rgb(color)).into_any_element());
                let line = div().absolute().bottom(px(1.5)).left(px(wide * 0.5 - side * 0.33)).w(px(side * 0.66));
                let line = line.h(px(3.)).rounded_full().bg(rgb(accent));
                let line = (shape.mark != Mark::None).then_some(line);
                let row = div().relative().flex().flex_shrink_0().items_center().h(px(tall)).map(|row| if faces.is_empty() { row.children(APPS.map(app)) } else { row.children(faces) });
                row.children(line).into_any_element()
            }
            Part::Start => boxed(start_sign(side)),
            Part::Wheel => sign(icon!("wheel")),
            Part::Desktop => sign(icon!("display")),
            Part::Search => sign(icon!("search")),
            Part::Tasks => sign(icon!("tasks")),
            Part::Widgets => sign(icon!("widgets")),
            Part::Hidden => tray(vec![icon!("chevron")]),
            Part::Quick => tray(vec![icon!("cable"), icon!("speaker")]),
            Part::Notices => tray(vec![icon!("bell-line")]),
            Part::Media => row()
                .gap(px(8.))
                .child(div().size(px(side)).rounded(px(side * 0.2)).bg(blend(135., rgb(0xffc27a), rgb(0xa56bd6))))
                .child(words(&self.labels.song))
                .into_any_element(),
            Part::Music if self.style.music.place == Place::Behind => return None,
            Part::Music => div()
                .flex_shrink_0()
                .w(px(self.style.music.width.min(260) as f32))
                .h(px(tall - 6.))
                .opacity(self.style.music.opacity as f32 / 100.)
                .child(self.music())
                .into_any_element(),
            Part::Network => number(icon!("globe"), &self.labels.speed).into_any_element(),
            Part::Processor => percent(icon!("chip"), "12").into_any_element(),
            Part::Memory => percent(icon!("memory"), "46").into_any_element(),
            Part::Battery => percent(icon!("battery"), "81").into_any_element(),
            Part::Volume => percent(icon!("sound"), "60").into_any_element(),
            Part::Work => return None,
            Part::Clock => {
                let time = now();
                let mut text = format!("{:02}:{:02}", time.hour, time.minute);
                if self.style.parts.seconds {
                    text += &format!(":{:02}", time.second);
                }
                let clock = div().flex().flex_col().flex_shrink_0().items_end().px(px(8.)).child(words(&text));
                let has_date = self.style.parts.date && shape.has_two_lines();
                let date = format!("{:02}.{:02}.{}", time.day, time.month, time.year);
                clock.line_height(font_size(shape.letter_size as f32 * 1.33)).when(has_date, |clock| clock.child(words(&date))).into_any_element()
            }
        })
    }

    fn side(&self, side: Side, surface: &Surface) -> Vec<AnyElement> {
        let parts = self.style.parts.of(side).iter();
        parts.filter_map(|part| self.placed(*part, surface)).collect()
    }

    fn pill(&self, surface: &Surface, has_music: bool) -> Div {
        let shape = &self.style.shape;
        let corner = shape.corner_radius();
        let skin = Skin { corner, is_top: shape.edge == Edge::Top };
        let made = surface.clone();
        let back = canvas(|_, _, _| (), move |area, (), window, _| skin.paint(&made, area, window));
        let is_behind = has_music && self.style.music.place == Place::Behind;
        let music = is_behind.then(|| {
            div()
                .absolute()
                .inset_0()
                .opacity(self.style.music.opacity as f32 / 100.)
                .child(self.music())
        });
        div()
            .relative()
            .flex()
            .items_center()
            .gap(px(shape.part_gap as f32))
            .h(px(shape.thickness as f32))
            .px(px(LEAST_PAD.max(shape.part_gap as f32).max(corner * 0.6)))
            .child(back.absolute().inset_0().size_full())
            .children(music)
    }

    fn bar(&self) -> Div {
        let shape = &self.style.shape;
        let surface = self.surface();
        let [left, middle, right] = [Side::Left, Side::Middle, Side::Right].map(|side| self.side(side, &surface));
        let group = |row: Vec<AnyElement>| div().flex().items_center().min_w_0().gap(px(shape.part_gap as f32)).children(row);
        let gap = if shape.floats() { shape.gap as f32 } else { 0. };
        let row = div()
            .absolute()
            .left_0()
            .right_0()
            .flex()
            .items_center()
            .h(px(shape.space()))
            .px(px(gap))
            .gap(px(ISLANDS));
        let row = if shape.edge == Edge::Top { row.top_0() } else { row.bottom_0() };
        let is_wide = shape.shape == Shape::Strip || shape.shape == Shape::Island && shape.fills_width;
        if is_wide {
            let pill = self.pill(&surface, true).w_full();
            return row.child(
                pill.child(group(left).flex_1())
                    .child(group(middle).flex_shrink_0())
                    .child(group(right).flex_1().justify_end()),
            );
        }
        if shape.shape == Shape::Islands {
            let island = |place: usize, row: Vec<AnyElement>| {
                let pill = (!row.is_empty()).then(|| self.pill(&surface, place == 0).children(row));
                div().flex().min_w_0().children(pill)
            };
            return row
                .child(island(0, left).flex_1())
                .child(island(1, middle).flex_shrink_0())
                .child(island(2, right).flex_1().justify_end());
        }
        let row = match shape.align {
            Align::Start => row.justify_start(),
            Align::Center => row.justify_center(),
            Align::End => row.justify_end(),
        };
        let parts = left.into_iter().chain(middle).chain(right);
        row.child(self.pill(&surface, true).flex_shrink_0().children(parts))
    }
}

fn growth(place: usize, most: f32) -> f32 {
    let away = (place as f32 - 2.).abs();
    if away > 2. { 1. } else { 1. + (most - 1.) * (1. - away / 2.4).powi(2) }
}

impl Render for BarPreview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look_again = {
            let (preview, spots) = (cx.weak_entity(), self.spots.clone());
            let look = move |_: Bounds<Pixels>, _: &mut Window, cx: &mut App| {
                if spots.have_moved() {
                    cx.defer(move |cx| {
                        let _ = preview.update(cx, |_, cx| cx.notify());
                    });
                }
            };
            canvas(look, |_, (), _, _| ()).absolute().size_0()
        };
        let shape = &self.style.shape;
        let is_top = shape.edge == Edge::Top;
        let (space, height) = (shape.space(), (ROOM + shape.space()).max(HEIGHT));
        let shows_behind = matches!(self.style.color.fill, Fill::Clear | Fill::Glass);
        let scene = if shows_behind { div().child(wallpaper()) } else { div().child(monitor(is_top, space)) };
        let time = now();
        let live = self.labels.live.replace("{time}", &format!("{:02}:{:02}", time.hour, time.minute));
        let at_end = |label: Div| if is_top { label.bottom(px(AWAY)) } else { label.top(px(AWAY)) };
        div()
            .relative()
            .flex_shrink_0()
            .w_full()
            .h(px(height))
            .overflow_hidden()
            .rounded_b(corner_size(13.))
            .bg(blend(180., rgb(tone(0x1a1a1f)), rgb(tone(0x141418))))
            .child(self.spots.measure(WHOLE))
            .child(scene.absolute().inset_0())
            .child(player(is_top, space, shows_behind))
            .child(self.bar())
            .child(at_end(label(live.into(), true)).left(px(AWAY)))
            .child(at_end(label(self.labels.ground.clone(), false)).right(px(AWAY)))
            .child(look_again)
    }
}

#[derive(Default)]
pub struct Stills {
    known: HashMap<Kind, Still>,
}

struct Still {
    scene: Scene,
    example: Example,
    steps: usize,
}

impl Stills {
    pub fn paint(&mut self, kind: Kind) -> AnyElement {
        let new = || Still { scene: Scene::new(kind), example: Example::default(), steps: 0 };
        let still = self.known.entry(kind).or_insert_with(new);
        if still.steps < 2 {
            still.steps += 1;
            let manner = super::settings::MusicStyle::default().manner(kind, false);
            for _ in 0..STILL_STEPS {
                still.example.step(1. / 30., &manner);
                let tones = palette(Tint::Sunset);
                let step = Step { kind, variant: kind.start(), tones, passed: 1. / 30., drift: 0., is_calm: false };
                still.scene.step(still.example.sound(), step);
            }
        }
        still.scene.canvas(still.example.sound(), kind.start()).into_any_element()
    }
}
