use crate::main_window::{Dialog, MainWindow};
use crate::style::*;
use crate::wheel::{ColorFormat, Mode, Tool, ToolOptions};
use gpui::prelude::*;
use gpui::*;

type Switch = (&'static str, fn(&mut ToolOptions) -> &mut bool);
type Choice = (&'static str, bool, fn(&mut ToolOptions, Tool));

struct Main {
    name: &'static str,
    choices: Vec<Choice>,
}

fn main_option(tool: Tool, used: &ToolOptions) -> Main {
    let (name, choices): (_, Vec<Choice>) = match tool {
        Tool::QuickNote => ("after_note", vec![
            ("note_closes", !used.note_stays, |tools, _| tools.note_stays = false),
            ("note_stays", used.note_stays, |tools, _| tools.note_stays = true),
        ]),
        Tool::Calculator => ("place", vec![
            ("beside_wheel", !used.calculator_full, |tools, _| tools.calculator_full = false),
            ("large_panel", used.calculator_full, |tools, _| tools.calculator_full = true),
        ]),
        Tool::ColorPicker => ("color_format", vec![
            ("hex", used.color_format == ColorFormat::Hex, |tools, _| {
                tools.color_format = ColorFormat::Hex;
            }),
            ("rgb", used.color_format == ColorFormat::Rgb, |tools, _| {
                tools.color_format = ColorFormat::Rgb;
            }),
            ("hsl", used.color_format == ColorFormat::Hsl, |tools, _| {
                tools.color_format = ColorFormat::Hsl;
            }),
        ]),
        Tool::Screenshot => {
            let (saves, copies) = (used.screenshot_saves, used.screenshot_copies);
            ("screenshot_place", vec![
                ("folder", saves && !copies, |tools, _| {
                    (tools.screenshot_saves, tools.screenshot_copies) = (true, false);
                }),
                ("clipboard", copies && !saves, |tools, _| {
                    (tools.screenshot_saves, tools.screenshot_copies) = (false, true);
                }),
                ("both", saves && copies, |tools, _| {
                    (tools.screenshot_saves, tools.screenshot_copies) = (true, true);
                }),
            ])
        }
        Tool::Ruler => ("ruler_line", vec![
            ("free", !used.ruler_straight, |tools, _| tools.ruler_straight = false),
            ("straight", used.ruler_straight, |tools, _| tools.ruler_straight = true),
        ]),
        Tool::Sound => ("sound_step", vec![
            ("two", used.sound_step == 2, |tools, _| tools.sound_step = 2),
            ("five", used.sound_step == 5, |tools, _| tools.sound_step = 5),
            ("ten", used.sound_step == 10, |tools, _| tools.sound_step = 10),
        ]),
        Tool::System => ("system_pace", vec![
            ("one_second", used.system_seconds == 1, |tools, _| tools.system_seconds = 1),
            ("two_seconds", used.system_seconds == 2, |tools, _| tools.system_seconds = 2),
            ("five_seconds", used.system_seconds == 5, |tools, _| tools.system_seconds = 5),
        ]),
        Tool::Clipboard => ("clipboard_history", vec![
            ("off", !used.clipboard_history, |tools, _| tools.clipboard_history = false),
            ("on", used.clipboard_history, |tools, _| tools.clipboard_history = true),
        ]),
        Tool::Stopwatch => ("stopwatch_shows", vec![
            ("hundredths", !used.stopwatch_seconds, |tools, _| tools.stopwatch_seconds = false),
            ("seconds", used.stopwatch_seconds, |tools, _| tools.stopwatch_seconds = true),
        ]),
        Tool::Converter => ("converter_start", vec![
            ("length", used.converter_start == "length", |tools, _| {
                tools.converter_start = "length".to_owned();
            }),
            ("mass", used.converter_start == "mass", |tools, _| {
                tools.converter_start = "mass".to_owned();
            }),
            ("temperature", used.converter_start == "temperature", |tools, _| {
                tools.converter_start = "temperature".to_owned();
            }),
        ]),
        Tool::Media => ("media_shows", vec![
            ("all_players", !used.media_playing, |tools, _| tools.media_playing = false),
            ("only_playing", used.media_playing, |tools, _| tools.media_playing = true),
        ]),
        Tool::Brightness => ("brightness_step", vec![
            ("two", used.brightness_step == 2, |tools, _| tools.brightness_step = 2),
            ("five", used.brightness_step == 5, |tools, _| tools.brightness_step = 5),
            ("ten", used.brightness_step == 10, |tools, _| tools.brightness_step = 10),
        ]),
        Tool::VideoRecorder => ("video_rate", vec![
            ("fps30", used.video.rate() == 30, |tools, _| tools.video.rate = 30),
            ("fps60", used.video.rate() == 60, |tools, _| tools.video.rate = 60),
            ("fps120", used.video.rate() == 120, |tools, _| tools.video.rate = 120),
        ]),
        _ => {
            let in_app = used.in_app.contains(&tool);
            ("place", vec![
                ("beside_wheel", !in_app, |tools, tool| tools.in_app.retain(|known| *known != tool)),
                ("in_app", in_app, |tools, tool| {
                    if !tools.in_app.contains(&tool) {
                        tools.in_app.push(tool);
                    }
                }),
            ])
        }
    };
    Main { name, choices }
}

fn switches(tool: Tool) -> &'static [Switch] {
    match tool {
        Tool::QuickNote => &[("note_kept", |tools| &mut tools.note_kept)],
        Tool::Scan => &[("rescan", |tools| &mut tools.rescan)],
        Tool::Calculator => &[
            ("calculator_copies", |tools| &mut tools.calculator_copies),
            ("calculator_radians", |tools| &mut tools.calculator_radians),
        ],
        Tool::ColorPicker => &[
            ("color_strip", |tools| &mut tools.color_strip),
            ("color_panel", |tools| &mut tools.color_panel),
        ],
        _ => &[],
    }
}

impl MainWindow {
    pub fn tool_options(&self, cx: &mut Context<Self>) -> Div {
        let slice = self.wheel.slice;
        let tool = self.wheel.draft.slices.get(slice).copied().unwrap_or(Tool::Settings);
        let more = (switches(tool).len() > 1).then(|| {
            div()
                .id("more_options")
                .role(Role::Button)
                .aria_label(self.text("tool_options.more"))
                .tab_index(0)
                .p(px(3.))
                .rounded(corner_size(5.))
                .cursor_pointer()
                .hover(|style| style.bg(shade(0x20)))
                .focus_visible(|style| style.bg(shade(0x20)))
                .child(icon!("sliders").size(px(15.)).text_color(rgb(muted_color())))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_dialog(Dialog::ToolOptions(tool), window, cx);
                }))
        });
        let main = main_option(tool, &self.settings.tools);
        let first = switches(tool).first().map(|(name, value)| {
            let text = self.text(&format!("tool_options.{name}"));
            let is_on = *value(&mut self.settings.tools.clone());
            let switch = switch(*name, is_on, text.clone()).on_click(cx.listener(|this, _, _, cx| {
                this.change_tools(|tools| *value(tools) ^= true, cx);
            }));
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .h(px(26.))
                .mt(px(14.))
                .child(muted(13.).min_w_0().truncate().child(text))
                .child(switch)
        });
        panel()
            .flex_shrink_0()
            .w(px(237.))
            .pt(px(14.))
            .px(px(16.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .h(px(23.))
                    .child(title(14.5, self.tool_heading(tool)).min_w_0().truncate())
                    .children(more),
            )
            .child(
                muted(13.)
                    .mt(px(7.))
                    .h(px(20.))
                    .truncate()
                    .child(self.text(&format!("tool_options.{}", main.name))),
            )
            .child(self.main_choices(tool, main.choices, cx))
            .children(first)
    }

    pub fn tool_heading(&self, tool: Tool) -> SharedString {
        let name = self.text(&format!("wheel.tool.{}", tool.name()));
        let heading = self.text("tool_options.title").replace("{tool}", &name);
        self.translation.capitals(&heading).into()
    }

    pub fn all_tool_options(&self, tool: Tool, cx: &mut Context<Self>) -> Div {
        let switches: Vec<_> = switches(tool)
            .iter()
            .map(|(name, value)| self.option_switch(name, *value, cx))
            .collect();
        let start = (tool == Tool::Calculator).then(|| self.start_modes(cx));
        div().flex().flex_col().gap(px(12.)).children(switches).children(start)
    }

    fn main_choices(&self, tool: Tool, choices: Vec<Choice>, cx: &mut Context<Self>) -> Div {
        let color = highlight_color();
        segments().children(choices.into_iter().map(|(name, used, choose)| {
            let text = self.text(&format!("tool_options.{name}"));
            segment(name, None, text, used, color).on_click(cx.listener(move |this, _, _, cx| {
                this.change_tools(|tools| choose(tools, tool), cx);
            }))
        }))
    }

    pub fn change_tools(
        &mut self,
        change: impl FnOnce(&mut ToolOptions),
        cx: &mut Context<Self>,
    ) {
        change(&mut self.settings.tools);
        self.save_settings(cx);
        self.update_copies(cx);
        cx.notify();
    }

    fn option_switch(
        &self,
        name: &'static str,
        value: fn(&mut ToolOptions) -> &mut bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let is_on = *value(&mut self.settings.tools.clone());
        div().child(checkbox(name, is_on, self.text(&format!("tool_options.{name}"))).on_click(
            cx.listener(move |this, _, _, cx| {
                this.change_tools(|tools| *value(tools) ^= true, cx);
            }),
        ))
    }

    fn start_modes(&self, cx: &mut Context<Self>) -> Div {
        let used = self.settings.tools.calculator_start;
        let color = highlight_color();
        let modes = Mode::ALL.map(|(mode, name)| {
            let text = self.text(&format!("calculator.{name}"));
            segment(name, None, text, mode == used, color).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.change_tools(|tools| tools.calculator_start = mode, cx);
                },
            ))
        });
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(muted(13.).child(self.text("tool_options.start_mode")))
            .child(segments().children(modes))
    }
}
