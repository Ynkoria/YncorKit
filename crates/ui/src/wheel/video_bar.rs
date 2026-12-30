use crate::feature::Feature;
use crate::main_window::{MainWindow, written};
use crate::pages::open_path;
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use std::path::PathBuf;
use std::time::Duration;
use super::app_window::show_main;
use super::cover::open_popup;
use yncorkit_platform::overlay::{Dock, self};
use yncorkit_platform::screen;
use yncorkit_video::SoundKind;

const SIZE: (f32, f32) = (440., 52.);
const NOTE_HEIGHT: f32 = 26.;
const TOP: f32 = 14.;
const PACE: Duration = Duration::from_millis(100);
const METER: (f32, f32) = (4., 24.);

pub fn open_video_bar(main: &Entity<MainWindow>, notes: usize, cx: &mut App) {
    let height = SIZE.1 + NOTE_HEIGHT * notes as f32;
    let at = screen::pointer();
    let main = main.clone();
    let place = move |native| {
        overlay::keep_out_of_recordings(native);
        overlay::round(native);
        let dock = Dock {
            top: TOP,
            width: Some(SIZE.0),
            height: Some(height),
            takes_focus: false,
        };
        overlay::dock(native, at, dock)
    };
    open_popup(cx, place, move |window, cx| VideoBar::new(main, window, cx));
}

struct VideoBar {
    main: Entity<MainWindow>,
    _subscription: Subscription,
    _moving: Task<()>,
}

impl VideoBar {
    fn new(main: Entity<MainWindow>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let _subscription = cx.observe_in(&main, window, |_, main, window, cx| {
            if !main.read(cx).filming.needs_bar() {
                window.remove_window();
            }
            cx.notify();
        });
        let _moving = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(PACE).await;
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    return;
                }
            }
        });
        Self { main, _subscription, _moving }
    }
}

impl Render for VideoBar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let row = if let Some(left) = self.main.read(cx).filming.counting() {
            self.counting(left, cx)
        } else if self.main.read(cx).filming.is_active() {
            self.running(cx)
        } else {
            self.finished(cx)
        };
        let notes = self.main.read(cx).video_notes();
        let notes = notes.into_iter();
        div()
            .size_full()
            .flex()
            .flex_col()
            .px(px(14.))
            .border_1()
            .border_color(line_color())
            .bg(rgb(surface_color()))
            .font(app_font())
            .text_color(rgb(text_color()))
            .child(row)
            .children(notes.map(|note| muted(11.5).h(px(NOTE_HEIGHT)).truncate().child(note)))
    }
}

impl VideoBar {
    fn counting(&self, left: u32, cx: &mut Context<Self>) -> Div {
        let main = self.main.read(cx);
        let (text, cancel) = (main.text("video.starting"), main.text("button.cancel"));
        let cancel = button("cancel_video", ButtonKind::Plain, None, cancel);
        line()
            .child(title(22., left.to_string().into()).text_color(rgb(highlight_color())))
            .child(title(13.5, text).flex_1().truncate())
            .child(cancel.on_click(cx.listener(|this, _, _, cx| {
                this.main.update(cx, |main, cx| main.cancel_countdown(cx));
            })))
    }

    fn meters(&self, cx: &App) -> Div {
        let main = self.main.read(cx);
        let options = &main.settings.tools.video;
        let used = [
            (SoundKind::Computer, options.sound, icon!("sound")),
            (SoundKind::Microphone, options.microphone, icon!("microphone")),
        ];
        let meters = used.into_iter().filter(|(_, is_used, _)| *is_used).map(|(kind, _, icon)| {
            let level = main.filming.level(kind).sqrt().min(1.);
            let color = if level > 0.95 { alert_color() } else { good_color() };
            let fill = div().w_full().h(relative(level)).rounded_full().bg(rgb(color));
            let meter = div().flex().flex_col().justify_end().w(px(METER.0)).h(px(METER.1));
            div()
                .flex()
                .items_center()
                .gap(px(5.))
                .child(icon.size(px(14.)).text_color(rgb(muted_color())))
                .child(meter.rounded_full().bg(shade(0x20)).child(fill))
        });
        div().flex().items_center().gap(px(10.)).children(meters)
    }

    fn running(&self, cx: &mut Context<Self>) -> Div {
        let main = self.main.read(cx);
        let is_paused = main.filming.is_paused();
        let time = written(main.filming.length(), true);
        let (icon, name) = if is_paused {
            (icon!("play"), "stopwatch.start")
        } else {
            (icon!("pause"), "stopwatch.pause")
        };
        let (pause, stop) = (main.text(name), main.text("video.stop"));
        let light = if is_paused { muted_color() } else { alert_color() };
        line()
            .child(div().size(px(10.)).rounded_full().bg(rgb(light)))
            .child(title(15., time.into()))
            .child(self.meters(cx).flex_1())
            .child(button("pause_video", ButtonKind::Plain, Some(icon), pause).on_click(
                cx.listener(|this, _, _, cx| {
                    this.main.update(cx, |main, cx| {
                        main.filming.toggle_pause();
                        cx.notify();
                    });
                }),
            ))
            .child(
                button("stop_video", ButtonKind::Accent, Some(icon!("stop")), stop).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.main.update(cx, |main, cx| main.finish_video(cx));
                    }),
                ),
            )
    }

    fn finished(&self, cx: &mut Context<Self>) -> Div {
        let main = self.main.read(cx);
        let Some(path) = main.filming.finished().cloned() else {
            return line().child(title(13.5, main.text("video.saving")));
        };
        let names = ["video.watch", "video.edit", "video.folder", "video.done"];
        let [watch, edit, folder, done] = names.map(|name| main.text(name));
        let has_editor = main.has(Feature::Editor);
        let (video, film, place) = (path.clone(), path.clone(), path.parent().map(PathBuf::from));
        let edit = button("edit_video", ButtonKind::Plain, None, edit);
        let edit = edit.on_click(self.leave(cx, move |_, cx| {
            let film = film.clone();
            show_main(Some(Box::new(move |main, _, cx| main.open_editor(film, cx))), cx);
        }));
        let watch = button("watch_video", ButtonKind::Accent, Some(icon!("play")), watch);
        let watch = watch.on_click(self.leave(cx, move |_, cx| open_path(video.clone(), cx)));
        let folder = icon_button("video_folder", icon!("folder"), folder);
        let folder = folder.on_click(self.leave(cx, move |_, cx| {
            if let Some(place) = place.clone() {
                open_path(place, cx);
            }
        }));
        line()
            .child(icon!("check").size(px(16.)).text_color(rgb(good_color())))
            .child(title(13.5, done).flex_1().truncate())
            .child(watch)
            .children(has_editor.then_some(edit))
            .child(folder)
    }

    fn leave(
        &self,
        cx: &mut Context<Self>,
        work: impl Fn(&mut MainWindow, &mut Context<MainWindow>) + 'static,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        cx.listener(move |this, _, _, cx| {
            this.main.update(cx, |main, cx| {
                work(main, cx);
                main.leave_finished(cx);
            });
        })
    }
}

fn line() -> Div {
    div().flex().flex_1().items_center().gap(px(10.))
}
