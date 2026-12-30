use crate::feature::Feature;
use crate::main_window::{MainWindow, Page, Place, written};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::super::control::{Choice, choose, leave_for, open_cover};
use super::super::{Preset, Tool, VideoOptions, WheelWindow};
use super::{Panel, rows};

type Source = fn(&mut VideoOptions) -> &mut bool;

impl WheelWindow {
    pub fn video_card(&self, panel: &Panel, cx: &mut Context<Self>) -> Div {
        let main = panel.main.read(cx);
        if !main.has(Feature::Recorder) {
            let texts = ["wheel.tool.video_recorder", "video.turned_off", "video.turn_on"];
            let [name, off, turn_on] = texts.map(|name| main.text(name));
            let turn_on = button("turn_on_recorder", ButtonKind::Accent, None, turn_on)
                .on_click(self.press_video(|main, cx| main.toggle_feature(Feature::Recorder, cx), cx));
            return rows::card()
                .child(rows::heading(name, Some(off)))
                .child(div().flex().justify_center().pb(px(16.)).child(turn_on));
        }
        let (is_active, is_busy) = (main.filming.is_active(), main.filming.is_busy());
        let busy = main.text("video.busy");
        let card = rows::card().child(self.video_heading(main));
        if is_busy {
            card.child(rows::note(busy))
        } else if is_active {
            card.child(self.filming_row(panel, cx))
        } else {
            card.child(self.presets(panel, cx))
                .child(self.sources(panel, cx))
                .child(self.start_buttons(panel, cx))
        }
    }

    fn video_heading(&self, main: &MainWindow) -> Div {
        let used = &main.settings.tools.video;
        let mut details = vec![used.level.name().to_owned(), format!("{} fps", used.rate())];
        details.extend(used.bitrate().map(|bitrate| format!("{bitrate} Mbps")));
        details.push("MP4".to_owned());
        let key = used.shortcut.then(|| {
            div()
                .flex_shrink_0()
                .px(px(9.))
                .py(px(3.))
                .rounded(corner_size(6.))
                .border_1()
                .border_color(shade(0x24))
                .bg(shade(0x0d))
                .child(rows::faint(12.).child(used.key().text()))
        });
        let settings = main.text("video.settings");
        let hinted = settings.clone();
        let settings = icon_button("video_settings", icon!("gear"), settings)
            .tooltip(move |_, cx| hint(hinted.clone(), cx))
            .on_click(|_, _, cx| {
                leave_for(Box::new(|main, _, cx| main.go_to(Page::Recorder, cx)), cx);
            });
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(12.))
            .px(px(14.))
            .py(px(14.))
            .child(icon_tile(icon!("video"), 38.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(title(15.5, main.text("wheel.tool.video_recorder")).truncate())
                    .child(rows::faint(12.).truncate().child(details.join(" • "))),
            )
            .children(key)
            .child(settings)
    }

    fn presets(&self, panel: &Panel, cx: &mut Context<Self>) -> Div {
        let main = panel.main.read(cx);
        let used = main.settings.tools.video.preset();
        let texts = Preset::ALL.map(|preset| {
            let (level, rate) = preset.picture();
            let name = main.text(&format!("video.preset_{}", preset.name()));
            (preset, name, format!("{} • {rate} fps", level.name()))
        });
        let tiles = texts.map(|(preset, name, details)| {
            let is_used = used == Some(preset);
            let icon = match preset {
                Preset::Small => icon!("box"),
                Preset::Balanced => icon!("levels"),
                Preset::High => icon!("display"),
                Preset::Smooth => icon!("speed"),
            };
            let color = if is_used { highlight_color() } else { muted_color() };
            choice(("preset", preset as usize), is_used, name.clone())
                .flex_col()
                .items_start()
                .gap(px(6.))
                .p(px(11.))
                .child(icon.size(px(19.)).text_color(rgb(color)))
                .child(
                    div()
                        .w_full()
                        .child(title(13., name).truncate())
                        .child(rows::faint(11.).truncate().child(details)),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.with_main(cx, |main, cx| {
                        main.change_tools(|tools| tools.video.use_preset(preset), cx);
                    });
                }))
        });
        rows::tiles().pb(px(8.)).children(tiles)
    }

    fn sources(&self, panel: &Panel, cx: &mut Context<Self>) -> Div {
        let main = panel.main.read(cx);
        let used = &main.settings.tools.video;
        let sources: [(&str, bool, Svg, Source); 4] = [
            ("video.computer", used.sound, icon!("sound"), |video| &mut video.sound),
            ("video.microphone", used.microphone, icon!("microphone"), |video| &mut video.microphone),
            ("video.pointer_short", used.pointer, icon!("wheel"), |video| &mut video.pointer),
            ("video.camera", used.camera, icon!("camera"), |video| &mut video.camera),
        ];
        let sources = sources.map(|(name, is_on, icon, source)| (name, main.text(name), is_on, icon, source));
        let tiles = sources.map(|(id, name, is_on, icon, source)| {
            let color = if is_on { highlight_color() } else { muted_color() };
            choice(id, is_on, name.clone())
                .role(Role::Switch)
                .aria_toggled(if is_on { Toggled::True } else { Toggled::False })
                .items_center()
                .gap(px(8.))
                .h(px(38.))
                .px(px(11.))
                .child(icon.flex_shrink_0().size(px(16.)).text_color(rgb(color)))
                .child(div().min_w_0().truncate().text_size(font_size(12.5)).child(name))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.with_main(cx, |main, cx| {
                        main.change_tools(|tools| *source(&mut tools.video) ^= true, cx);
                    });
                }))
        });
        rows::tiles().pb(px(12.)).children(tiles)
    }

    fn start_buttons(&self, panel: &Panel, cx: &mut Context<Self>) -> Div {
        let main = panel.main.read(cx);
        let [whole, area] = ["video.whole_screen", "video.choose_area"].map(|name| main.text(name));
        let whole = button("record_screen", ButtonKind::Primary, Some(icon!("record")), whole);
        let area = button("record_area", ButtonKind::Plain, Some(icon!("scan")), area);
        div()
            .flex()
            .gap(px(8.))
            .px(px(12.))
            .pb(px(14.))
            .child(whole.h(px(42.)).flex_1().on_click(cx.listener(|this, _, _, cx| {
                this.with_main(cx, |main, cx| main.start_video(Place::Screen, cx));
                choose(Choice::Nothing, cx);
            })))
            .child(area.h(px(42.)).px(px(20.)).on_click(|_, _, cx| open_cover(Tool::VideoRecorder, cx)))
    }

    fn filming_row(&self, panel: &Panel, cx: &mut Context<Self>) -> Div {
        let main = panel.main.read(cx);
        let is_paused = main.filming.is_paused();
        let time = written(main.filming.length(), true);
        let (icon, name) = match is_paused {
            true => (icon!("play"), "stopwatch.start"),
            false => (icon!("pause"), "stopwatch.pause"),
        };
        let [pause, stop] = [name, "video.stop"].map(|name| main.text(name));
        let light = if is_paused { muted_color() } else { alert_color() };
        let pause = button("pause_video", ButtonKind::Plain, Some(icon), pause).h(px(42.));
        let stop = button("stop_video", ButtonKind::Primary, Some(icon!("stop")), stop).h(px(42.));
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(16.))
            .pb(px(14.))
            .child(div().size(px(11.)).rounded_full().bg(rgb(light)))
            .child(title(30., time.into()).flex_1())
            .child(pause.on_click(self.press_video(|main, cx| {
                main.filming.toggle_pause();
                cx.notify();
            }, cx)))
            .child(stop.on_click(self.press_video(MainWindow::finish_video, cx)))
    }

    fn press_video(
        &self,
        press: fn(&mut MainWindow, &mut Context<MainWindow>),
        cx: &mut Context<Self>,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        cx.listener(move |this, _, _, cx| this.with_main(cx, press))
    }
}

fn choice(id: impl Into<ElementId>, is_chosen: bool, name: SharedString) -> Stateful<Div> {
    let color = highlight_color();
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(name)
        .tab_index(0)
        .flex()
        .flex_1()
        .flex_basis(px(0.))
        .min_w_0()
        .rounded(corner_size(9.))
        .border_1()
        .cursor_pointer()
        .map(|tile| match is_chosen {
            true => tile.border_color(faded(color, 0xb0)).bg(chosen_color(color)),
            false => tile
                .border_color(shade(0x1c))
                .bg(shade(0x0d))
                .hover(|style| style.bg(shade(0x1c))),
        })
        .focus_visible(|style| style.border_color(rgb(text_color())))
}
