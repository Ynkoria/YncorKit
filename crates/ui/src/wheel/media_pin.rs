use crate::main_window::MainWindow;
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;
use super::Tool;
use super::control::native_window;
use super::cover::open_popup;
use super::panel::media::media_buttons;
use super::playing::Playing;
use yncorkit_platform::media::{Player, Press};
use yncorkit_platform::pin::{self, FrontWatch};
use yncorkit_platform::screen;

const SIZE: [f32; 2] = [350., 96.];
const COMPACT: f32 = 200.;
const COVER: f32 = 38.;
const RING: f32 = 32.;
const SIDE: f32 = 28.;
const LINE: f32 = 3.;
const LINE_EDGE: f32 = 7.;
const PACE: Duration = Duration::from_secs(1);
const SETTLING: [Duration; 3] =
    [Duration::ZERO, Duration::from_millis(80), Duration::from_millis(250)];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaPin {
    #[default]
    Off,
    Taskbar,
    Screen,
}

struct Pinned(WindowHandle<PinnedMedia>);

impl Global for Pinned {}

struct PinnedMedia {
    main: Entity<MainWindow>,
    playing: Entity<Playing>,
    place: MediaPin,
    grabbed: Option<[i32; 2]>,
    _front: Option<FrontWatch>,
    _holding: Vec<Task<()>>,
    _subscriptions: [Subscription; 2],
}

pub fn show_pin(main: &Entity<MainWindow>, cx: &mut App) {
    if cx.has_global::<Pinned>() {
        let old = cx.remove_global::<Pinned>().0;
        let _ = old.update(cx, |_, window, _| window.remove_window());
    }
    let used = main.read(cx);
    let tools = &used.settings.tools;
    let (place, at) = (tools.media_pin, tools.media_pin_at);
    if place == MediaPin::Off || used.is_turned_off(Tool::Media) {
        return;
    }
    let start = screen::pointer();
    let main = main.clone();
    let put = move |native| {
        pin::keep_focus_elsewhere(native);
        match place {
            MediaPin::Taskbar => pin::hold_on_taskbar(native).map(|_| ()),
            _ => pin::put_on_screen(native, at, SIZE, start),
        }
    };
    open_popup(cx, put, move |window, cx| PinnedMedia::new(main, place, window, cx));
}

impl PinnedMedia {
    fn new(
        main: Entity<MainWindow>,
        place: MediaPin,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        if let Some(handle) = window.window_handle().downcast::<Self>() {
            cx.set_global(Pinned(handle));
        }
        let playing = cx.new(Playing::new);
        let _subscriptions = [
            cx.observe(&playing, |_, _, cx| cx.notify()),
            cx.observe_in(&main, window, |_, main, window, cx| {
                if main.read(cx).is_turned_off(Tool::Media) {
                    window.remove_window();
                }
                cx.notify();
            }),
        ];
        let native = native_window(window).filter(|_| place == MediaPin::Taskbar);
        let (_front, _holding) = match native {
            Some(native) => hold(native, cx),
            None => (None, Vec::new()),
        };
        Self { main, playing, place, grabbed: None, _front, _holding, _subscriptions }
    }

    fn follow(&mut self, window: &Window, cx: &mut Context<Self>) {
        let (Some([left, top]), Some(native)) = (self.grabbed, native_window(window)) else {
            return;
        };
        let at = screen::pointer();
        cx.spawn(async move |_, _| pin::move_to(native, [at.x - left, at.y - top]).ok()).detach();
    }

    fn grab(&mut self, window: &Window) {
        if self.place != MediaPin::Screen {
            return;
        }
        let at = screen::pointer();
        let corner = native_window(window).and_then(pin::corner_of);
        self.grabbed = corner.map(|[left, top]| [at.x - left, at.y - top]);
    }

    fn release(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.grabbed.take().is_none() {
            return;
        }
        let at = native_window(window).and_then(pin::corner_of);
        self.main.update(cx, |main, cx| {
            if main.settings.tools.media_pin_at != at {
                main.change_tools(|tools| tools.media_pin_at = at, cx);
            }
        });
    }

    fn names(&self, player: &Player, cx: &App) -> (SharedString, SharedString) {
        let main = self.main.read(cx);
        if main.streaming() || player.title.trim().is_empty() {
            return (main.counted_text("media.player", 1), SharedString::default());
        }
        (player.title.clone().into(), player.artist.clone().into())
    }

    fn unpin(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let name = self.main.read(cx).text("media.unpin");
        let hinted = name.clone();
        div()
            .id("unpin")
            .role(Role::Button)
            .aria_label(name)
            .p(px(6.))
            .rounded(corner_size(6.))
            .cursor_pointer()
            .hover(|style| style.bg(shade(0x24)))
            .tooltip(move |_, cx| hint(hinted.clone(), cx))
            .child(icon!("close").size(px(9.)).text_color(rgb(muted_color())))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|this, _, window, cx| {
                this.main.update(cx, |main, cx| {
                    main.change_tools(|tools| tools.media_pin = MediaPin::Off, cx);
                });
                window.remove_window();
            }))
    }

    fn cover(&self, side: f32, cx: &App) -> Div {
        let is_hidden = self.main.read(cx).streaming();
        let picture: Option<Arc<Image>> = self.playing.read(cx).picture().filter(|_| !is_hidden);
        let content = match picture {
            Some(image) => img(image)
                .size_full()
                .object_fit(ObjectFit::Cover)
                .rounded(corner_size(6.))
                .into_any_element(),
            None => icon!("media")
                .size(px(side * 0.45))
                .text_color(rgb(highlight_color()))
                .into_any_element(),
        };
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .size(px(side))
            .rounded(corner_size(6.))
            .overflow_hidden()
            .bg(shade(0x14))
            .child(content)
    }

    fn content(&self, is_compact: bool, cx: &mut Context<Self>) -> Div {
        if self.place == MediaPin::Taskbar {
            return self.taskbar_content(is_compact, cx);
        }
        let side = SIZE[1] - 24.;
        let row = div().flex().size_full().items_center();
        let Some(player) = self.playing.read(cx).first().cloned() else {
            let none = self.main.read(cx).text("media.none");
            return row
                .gap(px(10.))
                .child(self.cover(side, cx))
                .child(muted(12.5).flex_1().min_w_0().truncate().child(none))
                .child(self.unpin(cx));
        };
        let (name, artist) = self.names(&player, cx);
        let main = self.main.clone();
        let playing = self.playing.clone();
        let buttons = media_buttons(0, &player, &main, &playing, cx);
        let buttons = buttons.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
        let names = div()
            .flex_1()
            .min_w_0()
            .child(title(14., name).truncate())
            .child(muted(12.5).truncate().child(artist));
        let part = player.position.as_secs_f32() / player.length.as_secs_f32().max(1.);
        let details = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .h_full()
            .justify_between()
            .child(div().flex().items_start().child(names).child(self.unpin(cx)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(buttons)
                    .children((!player.length.is_zero()).then(|| meter(part, highlight_color()).flex_1())),
            );
        row.gap(px(13.)).child(self.cover(side, cx)).child(details)
    }
    fn taskbar_content(&self, is_compact: bool, cx: &mut Context<Self>) -> Div {
        let row = div().relative().flex().size_full().items_center().gap(px(9.)).pr(px(5.));
        let row = if is_compact { row.justify_center().pl(px(5.)) } else { row.pl(px(5.)) };
        let Some(player) = self.playing.read(cx).first().cloned() else {
            let none = self.main.read(cx).text("media.none");
            return row
                .children((!is_compact).then(|| self.cover(COVER, cx)))
                .child(muted(12.).flex_1().min_w_0().truncate().child(none))
                .child(self.unpin(cx));
        };
        let buttons = self.taskbar_buttons(&player, cx);
        let line = (!player.length.is_zero()).then(|| {
            let part = player.position.as_secs_f32() / player.length.as_secs_f32();
            let line = div().h_full().w(relative(part.clamp(0., 1.))).rounded_full();
            div()
                .absolute()
                .left(px(LINE_EDGE))
                .right(px(LINE_EDGE))
                .bottom_0()
                .h(px(LINE))
                .child(line.bg(rgb(highlight_color())).shadow(glow(highlight_color(), 0xff, 9.)))
        });
        if is_compact {
            return row.child(buttons).children(line);
        }
        let (name, artist) = self.names(&player, cx);
        let artist = div()
            .text_size(font_size(11.))
            .text_color(rgb(highlight_color()))
            .truncate()
            .child(artist);
        let names = div().flex_1().min_w_0().child(title(12.5, name).truncate()).child(artist);
        row.child(self.cover(COVER, cx))
            .child(names)
            .child(buttons)
            .child(self.unpin(cx))
            .children(line)
    }

    fn taskbar_buttons(&self, player: &Player, cx: &App) -> Div {
        let main = self.main.read(cx);
        let (icon, toggle) = match player.is_playing {
            true => (icon!("pause"), "media.pause"),
            false => (icon!("play"), "media.play"),
        };
        let presses = [
            (icon!("previous"), "media.previous", player.can_previous, Press::Previous),
            (icon, toggle, player.can_toggle, Press::Toggle),
            (icon!("next"), "media.next", player.can_next, Press::Next),
        ];
        let buttons = presses.map(|(icon, name, is_ready, press)| {
            let is_main = press == Press::Toggle;
            let (id, playing) = (player.id.clone(), self.playing.clone());
            let side = if is_main { RING } else { SIDE };
            div()
                .id(name)
                .role(Role::Button)
                .aria_label(main.text(name))
                .flex()
                .items_center()
                .justify_center()
                .size(px(side))
                .rounded_full()
                .when(is_main, |button| {
                    button
                        .border_2()
                        .border_color(rgb(highlight_color()))
                        .bg(faded(highlight_color(), 0x1c))
                })
                .child(icon.size(px(17.)).text_color(rgb(highlight_color())))
                .when(!is_ready, |button| button.opacity(0.35))
                .when(is_ready, |button| {
                    button
                        .cursor_pointer()
                        .hover(|style| style.bg(faded(highlight_color(), 0x40)))
                        .on_click(move |_, _, cx| {
                            playing.update(cx, |playing, cx| playing.press(id.clone(), press, cx));
                        })
                })
        });
        div().flex().flex_shrink_0().items_center().gap(px(4.)).children(buttons)
    }
}

impl Render for PinnedMedia {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let is_screen = self.place == MediaPin::Screen;
        let is_compact = window.viewport_size().width < px(COMPACT);
        let content = self.content(is_compact, cx);
        div()
            .size_full()
            .overflow_hidden()
            .p(px(if is_screen { 12. } else { 0. }))
            .rounded(corner_size(if is_screen { 12. } else { 8. }))
            .border_1()
            .border_color(if is_screen { line_color() } else { faded(highlight_color(), 0xb0).into() })
            .bg(if is_screen { faded(surface_color(), 0xf6) } else { rgb(taskbar_color()) })
            .font(app_font())
            .text_color(rgb(text_color()))
            .when(is_screen, |card| card.cursor(CursorStyle::OpenHand))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, _| this.grab(window)),
            )
            .on_mouse_move(cx.listener(|this, _, window, cx| this.follow(window, cx)))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| this.release(window, cx)),
            )
            .child(content)
    }
}

fn taskbar_color() -> u32 {
    let has_light_text = text_color() & 0xff > 0x80;
    if has_light_text { mix(surface_color(), 0x000000, 0.4) } else { surface_color() }
}

fn hold(native: isize, cx: &mut Context<PinnedMedia>) -> (Option<FrontWatch>, Vec<Task<()>>) {
    let (sender, receiver) = async_channel::unbounded();
    let front = FrontWatch::start(move || {
        let _ = sender.try_send(());
    });
    let checking = cx.spawn(async move |_, cx| {
        loop {
            cx.background_executor().timer(PACE).await;
            let _ = pin::hold_on_taskbar(native);
        }
    });
    let answering = cx.spawn(async move |_, cx| {
        while receiver.recv().await.is_ok() {
            for pause in SETTLING {
                cx.background_executor().timer(pause).await;
                let _ = pin::hold_on_taskbar(native);
            }
            while receiver.try_recv().is_ok() {}
        }
    });
    (Some(front), vec![checking, answering])
}
