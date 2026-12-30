mod actions;
mod brightness;
mod cleanup;
mod connector;
mod copies;
mod graph;
mod heat;
pub mod media;
mod mods;
mod network;
mod overview;
mod problems;
mod quick_settings;
mod recent_notes;
mod rows;
mod sound;
mod stopwatch;
mod system;
mod video;
mod writing;

use brightness::Brightness;
use crate::main_window::MainWindow;
use crate::style::*;
use crate::text_box::{Changed, Expanded, Submitted, TextBox};
use gpui::prelude::*;
use gpui::*;
use network::Network;
use recent_notes::RecentNotes;
use sound::Sound;
use std::time::Instant;
use super::control::{Choice, choose};
use super::playing::Playing;
use super::window::WheelWindow;
use super::{Shape, Tool};
use system::System;
use yncorkit_actions::Action;
use yncorkit_platform::overlay::Side;
use yncorkit_platform::time::now;

pub const EXTRA_WIDTH: f32 = 600.;
pub const HEIGHT: f32 = 500.;

const WIDTH: f32 = 550.;
const EDGE: f32 = 10.;
const HEADER_HEIGHT: f32 = 44.;
const GAP: f32 = 10.;
const SLIDE: f32 = 14.;
const TARGET: f32 = EDGE + HEADER_HEIGHT + GAP + 30.;

pub struct Panel {
    pub slice: Option<usize>,
    pub side: Side,
    tool: Tool,
    main: Entity<MainWindow>,
    asked: Option<Action>,
    input: Option<Entity<TextBox>>,
    message: Option<SharedString>,
    lines: Vec<(SharedString, SharedString)>,
    sound: Sound,
    system: System,
    brightness: Brightness,
    playing: Option<Entity<Playing>>,
    chooses_pin: bool,
    network: Network,
    recent_notes: RecentNotes,
    _ticking: Option<Task<()>>,
    closing: Option<Task<()>>,
    clock: SharedString,
    opened_at: Instant,
    _subscriptions: Vec<Subscription>,
}

impl Panel {
    pub fn main(&self) -> Entity<MainWindow> {
        self.main.clone()
    }

    pub fn new(
        tool: Tool,
        slice: Option<usize>,
        side: Side,
        main: Entity<MainWindow>,
        window: &mut Window,
        cx: &mut Context<WheelWindow>,
    ) -> Self {
        if tool == Tool::Scan && main.read(cx).settings.tools.rescan {
            main.update(cx, |main, cx| {
                if !main.scan.is_running() {
                    main.start_scan(cx);
                }
            });
        }
        if tool == Tool::Cleanup {
            main.update(cx, MainWindow::look_at_cleanup);
        }
        let mut _subscriptions = vec![cx.observe(&main, |_, _, cx| cx.notify())];
        let input = tool.takes_text().then(|| {
            let hint = main.read(cx).text(&format!("wheel.{}_example", tool.name()));
            let input = cx.new(|cx| {
                let input = TextBox::writing(hint, cx);
                if tool == Tool::QuickNote { input.with_lines() } else { input }
            });
            input.read(cx).focus.clone().focus(window, cx);
            _subscriptions.push(cx.subscribe(&input, |_, _, _: &Changed, cx| cx.notify()));
            _subscriptions.push(cx.subscribe(&input, |this, _, _: &Submitted, cx| this.submit(cx)));
            _subscriptions.push(cx.subscribe(&input, |this, _, _: &Expanded, cx| this.enlarge(cx)));
            input
        });
        let playing = (tool == Tool::Media).then(|| cx.new(Playing::new));
        _subscriptions.extend(playing.iter().map(|playing| cx.observe(playing, |_, _, cx| cx.notify())));
        let time = now();
        let system = if tool == Tool::System {
            System::start(main.read(cx).settings.tools.system_seconds, cx)
        } else {
            System::default()
        };
        Self {
            slice,
            side,
            tool,
            asked: None,
            input,
            message: None,
            lines: Vec::new(),
            sound: if tool == Tool::Sound { Sound::start(cx) } else { Sound::default() },
            system,
            brightness: if tool == Tool::Brightness {
                Brightness::start(cx)
            } else {
                Brightness::default()
            },
            playing,
            chooses_pin: false,
            network: if matches!(tool, Tool::Speed | Tool::Internet) {
                Network::start(cx)
            } else {
                Network::default()
            },
            recent_notes: if tool == Tool::QuickNote {
                RecentNotes::start(cx)
            } else {
                RecentNotes::default()
            },
            _ticking: (tool == Tool::Stopwatch).then(|| stopwatch::tick(cx)),
            closing: None,
            clock: format!("{:02}:{:02}", time.hour, time.minute).into(),
            opened_at: Instant::now(),
            _subscriptions,
            main,
        }
    }
}

impl WheelWindow {
    pub fn leave_panel(&mut self, cx: &mut Context<Self>) {
        if let Some(panel) = self.panel.take() {
            if panel.tool == Tool::Cleanup {
                panel.main.update(cx, |main, cx| main.forget_cleanup_soon(cx));
            }
        }
    }

    pub fn panel_layer(
        &self,
        shape: Shape,
        center: (f32, f32),
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let panel = self.panel.as_ref()?;
        let progress = self.progress(panel.opened_at, window);
        let accent = self.light();
        let height = 2. * center.1;
        let wheel_width = 2. * (shape.radius + super::margin(shape.radius));
        let (left, edge) = match panel.side {
            Side::Right => (wheel_width + EXTRA_WIDTH - WIDTH - EDGE, wheel_width + EXTRA_WIDTH - WIDTH - EDGE),
            Side::Left => (EDGE, EDGE + WIDTH),
        };
        let slide = SLIDE * (1. - progress) * if panel.side == Side::Right { -1. } else { 1. };
        let line = panel.slice.map(|slice| {
            connector::view(shape, slice, center, point(px(edge), px(TARGET)), accent, progress)
        });
        let body = div()
            .absolute()
            .left(px(left + slide))
            .top(px(EDGE))
            .w(px(WIDTH))
            .h(px(height - 2. * EDGE))
            .flex()
            .flex_col()
            .gap(px(GAP))
            .text_color(rgb(text_color()))
            .opacity(progress)
            .child(self.panel_header(panel, cx))
            .children(self.panel_content(panel, cx));
        Some(div().absolute().inset_0().children(line).child(body))
    }

    pub fn close_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        div()
            .id("close_wheel")
            .role(Role::Button)
            .tab_index(0)
            .p(px(7.))
            .rounded(corner_size(6.))
            .cursor_pointer()
            .hover(|style| style.bg(shade(0x24)))
            .focus_visible(|style| style.bg(shade(0x24)))
            .child(icon!("close").size(px(11.)).text_color(rgb(text_color())))
            .on_click(cx.listener(|_, _, _, cx| choose(Choice::Nothing, cx)))
    }

    fn panel_header(&self, panel: &Panel, cx: &mut Context<Self>) -> Div {
        let main = panel.main.read(cx);
        let streaming = main.streaming().then(|| {
            badge(highlight_color(), Some(icon!("eye-off")), main.text("privacy.streaming_on"))
        });
        let name = main.text("app.name");
        rows::card()
            .flex_row()
            .flex_shrink_0()
            .items_center()
            .gap(px(10.))
            .h(px(HEADER_HEIGHT))
            .px(px(14.))
            .child(logo(24.))
            .child(title(14., name))
            .child(rows::faint(12.).child(self.shortcut()))
            .child(div().flex_1())
            .children(streaming)
            .child(title(14., panel.clock.clone()))
            .child(self.close_button(cx))
    }

    fn panel_content(&self, panel: &Panel, cx: &mut Context<Self>) -> Vec<Div> {
        if let Some(input) = &panel.input {
            let mut cards = vec![self.writing_card(panel, input, cx)];
            cards.extend(self.recent_notes_card(panel, cx));
            return cards;
        }
        match panel.tool {
            Tool::Scan | Tool::Warnings => {
                vec![self.problem_card(panel, cx), self.quick_tools(panel, cx)]
            }
            Tool::Speed => self.speed_cards(panel, cx),
            Tool::Cleanup => vec![self.cleanup_card(panel, cx)],
            Tool::History => vec![self.history_card(panel, cx)],
            Tool::Internet => {
                let check = self.check_row(panel, cx);
                vec![
                    self.network_card(panel, cx),
                    self.action_card(panel, &actions::INTERNET, cx).child(check).pb(px(5.)),
                ]
            }
            Tool::Tools => vec![self.action_card(panel, &yncorkit_actions::ALL_ACTIONS, cx)],
            Tool::Settings => vec![self.settings_card(panel, cx)],
            Tool::Sound => vec![self.sound_card(panel, cx)],
            Tool::System => vec![self.system_card(panel, cx)],
            Tool::Clipboard => vec![self.copies_card(panel, cx)],
            Tool::Stopwatch => vec![self.stopwatch_card(panel, cx)],
            Tool::Media => vec![self.media_card(panel, cx)],
            Tool::Brightness => vec![self.brightness_card(panel, cx)],
            Tool::Mods => vec![self.mods_card(panel, cx)],
            Tool::VideoRecorder => vec![self.video_card(panel, cx)],
            _ => Vec::new(),
        }
    }
}
