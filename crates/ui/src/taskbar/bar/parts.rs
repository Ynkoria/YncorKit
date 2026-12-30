use super::Bar;
use super::pieces::Spot;
use crate::language::{Translation, format_size};
use crate::main_window::written;
use crate::style::{alert_color, blend, font_size, icon};
use crate::taskbar::link::Wish;
use crate::taskbar::settings::Part;
use crate::taskbar::skin::tinted;
use crate::taskbar::surface::Surface;
use gpui::prelude::*;
use gpui::*;
use std::time::Duration;
use yncorkit_platform::bar::{Edge, Panel, open_hidden_icons, open_panel};
use yncorkit_platform::media::Press;
use yncorkit_platform::network::AdapterKind;
use yncorkit_platform::sound::{Change, Source, change_level};

const LOUDER: i32 = 2;
const SONG_WIDTH: f32 = 190.;
const BUTTON: f32 = 28.;
const PLATE: f32 = 0.94;
const CORNER: f32 = 4.;
const HOVER: f32 = 0.09;
const LIT: f32 = 0.12;
pub const DESKTOP_WIDTH: f32 = 12.;
const DESKTOP: &str = "desktop_corner";
const PANES: [u32; 4] = [0x7fdcff, 0x4cc4fb, 0x35aef2, 0x1f8fe6];

fn row() -> Div {
    div().flex().flex_shrink_0().items_center().gap(px(6.))
}

impl Bar {
    pub fn part(&mut self, part: Part, made: &Surface, cx: &mut Context<Self>) -> Option<AnyElement> {
        let cells = match part {
            Part::Pins => self.pins(made, cx),
            Part::Apps => self.apps(made, cx),
            Part::Windows => self.windows_apps(made, cx),
            _ => {
                let paint = self.paint_of(Spot::Part(part), made);
                let element = self.single(part, paint.ink, cx)?;
                if !self.is_clear() {
                    return Some(element);
                }
                let plate = paint.plate.map(|color| div().absolute().inset_0().rounded(px(CORNER)).bg(tinted(color, PLATE)));
                let shown = row().relative().children(plate).child(element);
                return Some(shown.child(self.spots.measure(Spot::Part(part))).into_any_element());
            }
        };
        (!cells.is_empty()).then(|| div().flex().flex_shrink_0().children(cells).into_any_element())
    }

    fn faint(&self, ink: u32) -> Div {
        let shape = &self.style().shape;
        let (away, part) = if shape.is_bold { (1., 0.8) } else { (0., 1.) };
        let size = shape.letter_size as f32 - away;
        div().text_size(font_size(size)).text_color(tinted(ink, part)).whitespace_nowrap()
    }

    fn strong(&self, ink: u32) -> Div {
        let shape = &self.style().shape;
        div()
            .text_size(font_size(shape.letter_size as f32))
            .when(shape.is_bold, |text| text.font_weight(FontWeight::MEDIUM))
            .text_color(rgb(ink))
            .whitespace_nowrap()
    }

    fn letters(&self, width: f32) -> Pixels {
        font_size(width * self.style().shape.letter_size as f32 / 12.)
    }

    fn mark(&self, icon: Svg, ink: u32) -> Svg {
        icon.size(px(self.style().shape.sign_side())).flex_shrink_0().text_color(rgb(ink))
    }

    fn single(&self, part: Part, ink: u32, cx: &mut Context<Self>) -> Option<AnyElement> {
        let element = match part {
            Part::Pins | Part::Apps | Part::Windows => return None,
            Part::Start => {
                let sign = start_sign(self.style().shape.icon_side());
                let start = self.sign("start", sign, "taskbar.part.start", ink, cx, |_, _| open_panel(Panel::Start));
                row().child(start.id("start_tools").on_aux_click(cx.listener(|_, event: &ClickEvent, _, cx| {
                    if event.is_right_click() {
                        cx.stop_propagation();
                        open_panel(Panel::Tools);
                    }
                })))
            }
            Part::Search => {
                self.sign("search", self.large(icon!("search"), ink), "taskbar.part.search", ink, cx, |_, _| {
                    open_panel(Panel::Search);
                })
            }
            Part::Tasks => self.sign("tasks", self.large(icon!("tasks"), ink), "taskbar.part.tasks", ink, cx, |_, _| {
                open_panel(Panel::Tasks);
            }),
            Part::Widgets => {
                self.sign("widgets", self.large(icon!("widgets"), ink), "taskbar.part.widgets", ink, cx, |_, _| {
                    open_panel(Panel::Widgets);
                })
            }
            Part::Hidden => {
                let icon = if self.style().shape.edge == Edge::Top { icon!("down") } else { icon!("chevron") };
                let icons = vec![self.mark(icon, ink)];
                let button = self.tray("hidden", icons, ink);
                let button = button.on_click(cx.listener(|_, _, _, cx| {
                    cx.background_spawn(async { open_hidden_icons() }).detach();
                }));
                row().child(self.hinted(button, self.text("taskbar.part.hidden"), cx))
            }
            Part::Notices => {
                let icon = if self.facts.is_quiet { icon!("bell-quiet") } else { icon!("bell-line") };
                let button = self.tray("notices", vec![self.mark(icon, ink)], ink).px(px(6.));
                let button = button.on_click(cx.listener(|_, _, _, _| open_panel(Panel::Notices)));
                row().child(self.hinted(button, self.text("taskbar.part.notices"), cx))
            }
            Part::Quick => return Some(self.quick(ink, cx)),
            Part::Wheel => self.sign("wheel", self.large(icon!("wheel"), ink), "taskbar.part.wheel", ink, cx, |bar, _| {
                bar.wish(Wish::OpenWheel);
            }),
            Part::Desktop => {
                self.sign("desktop", self.large(icon!("display"), ink), "taskbar.part.desktop", ink, cx, |_, _| {
                    open_panel(Panel::Desktop);
                })
            }
            Part::Media => return self.song(ink, cx),
            Part::Music => return self.music_part(),
            Part::Network => self.network(ink),
            Part::Processor => self.percent(icon!("chip"), self.facts.processor, ink),
            Part::Memory => self.percent(icon!("memory"), self.facts.memory, ink),
            Part::Battery => {
                let (percent, is_plugged) = self.facts.battery?;
                let part = self.percent(icon!("battery"), Some(percent.into()), ink);
                return Some(part.when(is_plugged, |part| part.child(self.faint(ink).child("+"))).into_any_element());
            }
            Part::Volume => return Some(self.volume(ink, cx)),
            Part::Work => return self.running_work(ink, cx),
            Part::Clock => return Some(self.clock(ink, cx)),
        };
        Some(element.into_any_element())
    }

    pub fn hinted(
        &self,
        element: Stateful<Div>,
        name: SharedString,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let shows_names = self.style().shape.names;
        element.aria_label(name.clone()).on_hover(cx.listener(move |this, is_over: &bool, window, cx| {
            if *is_over && shows_names {
                this.hint = Some((name.clone(), window.mouse_position().x));
            } else if this.hint.as_ref().is_some_and(|(known, _)| *known == name) {
                this.hint = None;
            }
            cx.notify();
        }))
    }

    fn large(&self, icon: Svg, ink: u32) -> AnyElement {
        let side = self.style().shape.icon_side();
        icon.size(px(side * 0.86)).text_color(rgb(ink)).into_any_element()
    }

    fn sign(
        &self,
        id: &'static str,
        face: AnyElement,
        name: &str,
        ink: u32,
        cx: &mut Context<Self>,
        act: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> Div {
        let shape = &self.style().shape;
        let sign = div()
            .id(id)
            .role(Role::Button)
            .group(id)
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .w(px(shape.icon_side() + shape.spacing as f32))
            .h(px(shape.thickness as f32))
            .cursor_pointer()
            .child(self.cover(false, ink).group_hover(id, move |style| style.bg(tinted(ink, HOVER))))
            .child(face)
            .on_click(cx.listener(move |this, _, _, cx| act(this, cx)));
        row().child(self.hinted(sign, self.text(name), cx))
    }

    pub fn cover(&self, is_lit: bool, ink: u32) -> Div {
        let shape = &self.style().shape;
        let (thick, side) = (shape.thickness as f32, shape.icon_side());
        let inset = ((thick - side) / 3.).clamp(1., 4.);
        let beside = (shape.spacing as f32 / 5.).clamp(0., 2.);
        let cover = div().absolute().top(px(inset)).bottom(px(inset)).left(px(beside)).right(px(beside));
        cover.rounded(px(CORNER)).when(is_lit, |cover| cover.bg(tinted(ink, LIT)))
    }

    fn tray(&self, id: &'static str, content: Vec<Svg>, ink: u32) -> Stateful<Div> {
        let shape = &self.style().shape;
        div()
            .id(id)
            .role(Role::Button)
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(shape.sign_side() * 0.75))
            .h(px(shape.thickness as f32 - 8.))
            .px(px(shape.sign_side() * 0.5))
            .rounded(px(CORNER))
            .cursor_pointer()
            .hover(move |style| style.bg(tinted(ink, HOVER)))
            .children(content)
    }

    fn quick(&self, ink: u32, cx: &mut Context<Self>) -> AnyElement {
        let network = match self.facts.adapter {
            Some(AdapterKind::Wifi) => icon!("wifi"),
            Some(_) => icon!("cable"),
            None => icon!("offline"),
        };
        let is_muted = self.facts.volume.is_none_or(|(level, is_muted)| is_muted || level == 0);
        let sound = if is_muted { icon!("speaker-off") } else { icon!("speaker") };
        let battery = self.facts.battery.map(|_| icon!("battery"));
        let icons = [network, sound].into_iter().chain(battery).map(|icon| self.mark(icon, ink)).collect();
        let button = self.tray("quick", icons, ink).on_click(cx.listener(|_, _, _, _| open_panel(Panel::Quick)));
        self.hinted(self.scrolled(button, cx), self.text("taskbar.part.quick"), cx).into_any_element()
    }

    fn scrolled(&self, part: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        let level = self.facts.volume.map_or(0, |(level, _)| level);
        part.when(self.style().behavior.scroll_changes_sound, |part| {
            part.on_scroll(cx.listener(move |this, event: &ScrollEvent, _, cx| {
                let way = f32::from(event.delta.pixel_delta(px(20.)).y);
                if way != 0. {
                    let step = if way > 0. { LOUDER } else { -LOUDER };
                    let wanted = (level as i32 + step).clamp(0, 100) as u32;
                    this.change_volume(Change::Volume(wanted), cx);
                }
            }))
        })
    }

    fn percent(&self, icon: Svg, value: Option<u32>, ink: u32) -> Div {
        let text = value.map_or("–".to_owned(), |value| format!("%{value}"));
        let text = if self.translation.selected == "tr" { text } else { text.replace('%', "") + "%" };
        row()
            .gap(px(5.))
            .child(self.mark(icon, ink))
            .child(self.strong(ink).w(self.letters(36.)).child(text))
    }

    fn network(&self, ink: u32) -> Div {
        let speed = |arrow: &str, value: Option<u64>| {
            let text = value.map_or("–".to_owned(), |value| format_size(&self.translation, value) + "/s");
            self.faint(ink).child(format!("{arrow} {text}"))
        };
        let (up, down) = (speed("↑", self.facts.up), speed("↓", self.facts.down));
        if !self.style().shape.has_two_lines() {
            return row().child(div().w(self.letters(86.)).child(down));
        }
        row().child(div().w(self.letters(86.)).line_height(self.letters(15.)).child(up).child(down))
    }

    fn clock(&self, ink: u32, cx: &mut Context<Self>) -> AnyElement {
        let Some(time) = self.facts.time else {
            return div().into_any_element();
        };
        let mut hour = format!("{:02}:{:02}", time.hour, time.minute);
        if self.style().parts.seconds {
            hour += &format!(":{:02}", time.second);
        }
        let date = written_day(&self.translation, &time.date());
        let has_date = self.style().parts.date;
        let clock = self.strong(ink).child(hour);
        let day = self.faint(ink).child(date.clone());
        let clock = if !has_date {
            row().child(clock)
        } else if !self.style().shape.has_two_lines() {
            row().child(day).child(clock)
        } else {
            div().flex().flex_col().flex_shrink_0().items_end().line_height(self.letters(16.)).child(clock).child(day)
        };
        let clock = clock
            .justify_center()
            .h(px(self.style().shape.thickness as f32 - 8.))
            .pl(px(8.))
            .pr(px(4.))
            .rounded(px(CORNER))
            .cursor_pointer()
            .hover(move |style| style.bg(tinted(ink, HOVER)))
            .id("clock")
            .role(Role::Button)
            .on_click(cx.listener(|_, _, _, _| open_panel(Panel::Notices)));
        self.hinted(clock, date.into(), cx).into_any_element()
    }

    fn volume(&self, ink: u32, cx: &mut Context<Self>) -> AnyElement {
        let is_muted = self.facts.volume.is_none_or(|(_, is_muted)| is_muted);
        let icon = if is_muted { icon!("sound-off") } else { icon!("sound") };
        let known = self.facts.volume.map(|(level, _)| level);
        let part = self
            .percent(icon, known, ink)
            .id("volume")
            .role(Role::Button)
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| this.change_volume(Change::Muted(!is_muted), cx)));
        let part = self.scrolled(part, cx);
        self.hinted(part, self.text("taskbar.part.volume"), cx).into_any_element()
    }

    fn change_volume(&mut self, change: Change, cx: &mut Context<Self>) {
        if let Some((level, is_muted)) = &mut self.facts.volume {
            match change {
                Change::Volume(wanted) => *level = wanted,
                Change::Muted(wanted) => *is_muted = wanted,
            }
        }
        cx.background_spawn(async move {
            let _ = change_level(&Source::Output, change);
        })
        .detach();
        cx.notify();
    }

    fn running_work(&self, ink: u32, cx: &mut Context<Self>) -> Option<AnyElement> {
        let work = self.work;
        let time = |seconds: u64| written(Duration::from_secs(seconds), true);
        let film = work.film.map(|seconds| {
            let light = if work.is_paused { tinted(ink, 0.5) } else { rgb(alert_color()) };
            let pause = if work.is_paused { icon!("play") } else { icon!("pause") };
            row()
                .child(div().size(px(9.)).rounded_full().bg(light))
                .child(self.strong(ink).min_w(self.letters(38.)).child(time(seconds)))
                .child(self.small("pause_film", pause, "stopwatch.pause", ink, cx, |bar, _| {
                    bar.wish(Wish::PauseFilm);
                }))
                .child(self.small("stop_film", icon!("stop"), "video.stop", ink, cx, |bar, _| {
                    bar.wish(Wish::StopFilm);
                }))
        });
        let watch = work.stopwatch.map(|seconds| {
            row()
                .child(self.mark(icon!("stopwatch"), ink))
                .child(self.strong(ink).min_w(self.letters(38.)).child(time(seconds)))
        });
        (film.is_some() || watch.is_some())
            .then(|| row().gap(px(12.)).children(film).children(watch).into_any_element())
    }

    fn small(
        &self,
        id: &'static str,
        icon: Svg,
        name: &str,
        ink: u32,
        cx: &mut Context<Self>,
        act: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> Stateful<Div> {
        div()
            .id(id)
            .role(Role::Button)
            .aria_label(self.text(name))
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .size(px(BUTTON))
            .rounded_full()
            .cursor_pointer()
            .hover(move |style| style.bg(tinted(ink, 0.16)))
            .child(icon.size(px(14.)).text_color(rgb(ink)))
            .on_click(cx.listener(move |this, _, _, cx| act(this, cx)))
    }

    fn song(&self, ink: u32, cx: &mut Context<Self>) -> Option<AnyElement> {
        let playing = self.playing.as_ref()?;
        let known = playing.read(cx);
        let Some(player) = known.first().cloned() else {
            let is_kept = !self.style().parts.only_used;
            return is_kept.then(|| {
                row()
                    .child(self.mark(icon!("media"), ink))
                    .child(self.faint(ink).child(self.text("media.none")))
                    .into_any_element()
            });
        };
        let is_hidden = self.look.is_streaming || player.title.trim().is_empty();
        let title = if is_hidden { self.text("taskbar.part.media") } else { player.title.clone().into() };
        let artist = if is_hidden { SharedString::default() } else { player.artist.clone().into() };
        let side = self.style().shape.icon_side() * 1.1;
        let picture = known.picture().filter(|_| !is_hidden).map(|picture| {
            img(picture).size(px(side)).flex_shrink_0().rounded(px(side * 0.2)).object_fit(ObjectFit::Cover)
        });
        let names = div().min_w_0().max_w(px(SONG_WIDTH)).child(self.strong(ink).truncate().child(title));
        let names = if !self.style().shape.has_two_lines() || artist.is_empty() {
            names
        } else {
            names.line_height(self.letters(15.5)).child(self.faint(ink).truncate().child(artist))
        };
        let toggle = if player.is_playing { icon!("pause") } else { icon!("play") };
        let presses = [
            ("previous", icon!("previous"), "media.previous", player.can_previous, Press::Previous),
            ("toggle", toggle, "media.play", player.can_toggle, Press::Toggle),
            ("next", icon!("next"), "media.next", player.can_next, Press::Next),
        ];
        let buttons: Vec<_> = presses
            .into_iter()
            .filter(|(_, _, _, is_ready, _)| *is_ready)
            .map(|(id, icon, name, _, press)| {
                let player = player.id.clone();
                self.small(id, icon, name, ink, cx, move |bar, cx| {
                    if let Some(playing) = bar.playing.clone() {
                        playing.update(cx, |playing, cx| playing.press(player.clone(), press, cx));
                    }
                })
            })
            .collect();
        let buttons = div().flex().flex_shrink_0().children(buttons);
        Some(row().gap(px(8.)).children(picture).child(names).child(buttons).into_any_element())
    }

    fn music_part(&self) -> Option<AnyElement> {
        let style = &self.style().music;
        let music = self.music.as_ref().filter(|_| self.shows_music())?;
        let inset = 3.;
        let tall = self.style().shape.thickness as f32 - inset * 2.;
        let part = div().flex_shrink_0().w(px(style.width as f32)).h(px(tall)).rounded(px(6.));
        Some(part.opacity(style.opacity as f32 / 100.).child(music.canvas(style, self.kind)).into_any_element())
    }
}

pub fn desktop_corner(ink: u32) -> Stateful<Div> {
    let line = div().w(px(1.)).h(relative(0.4)).group_hover(DESKTOP, move |style| style.bg(tinted(ink, 0.5)));
    div()
        .id(DESKTOP)
        .group(DESKTOP)
        .absolute()
        .top_0()
        .bottom_0()
        .right_0()
        .w(px(DESKTOP_WIDTH))
        .flex()
        .items_center()
        .justify_center()
        .child(line)
        .on_click(|_, _, _| open_panel(Panel::Desktop))
}

pub fn start_sign(side: f32) -> AnyElement {
    let gap = (side / 16.).max(1.);
    let pane = |place: usize| {
        let color = blend(135., rgb(PANES[place]), rgb(PANES[(place + 1).min(PANES.len() - 1)]));
        div().size(px((side * 0.88 - gap) / 2.)).rounded(px(side * 0.045)).bg(color)
    };
    let line = |first: usize| div().flex().gap(px(gap)).child(pane(first)).child(pane(first + 1));
    div().flex().flex_col().flex_shrink_0().gap(px(gap)).child(line(0)).child(line(2)).into_any_element()
}

fn written_day(translation: &Translation, date: &str) -> String {
    let mut parts = date.splitn(3, '-');
    let mut text = translation.get("time.date").to_string();
    for name in ["{year}", "{month}", "{day}"] {
        text = text.replace(name, parts.next().unwrap_or_default());
    }
    text
}
