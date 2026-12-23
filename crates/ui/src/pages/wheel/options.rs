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
        let more = (!switches(tool).is_empty()).then(|| {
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
        panel()
            .flex_shrink_0()
            .w(px(238.))
            .pt(px(13.))
            .px(px(16.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .h(px(21.))
                    .child(title(14.5, self.tool_heading(tool)).min_w_0().truncate())
                    .children(more),
            )
            .child(
                muted(13.)
                    .mt(px(6.))
                    .mb(px(6.))
                    .child(self.text(&format!("tool_options.{}", main.name))),
            )
            .child(self.main_choices(tool, main.choices, cx))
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

    fn change_tools(&mut self, change: impl FnOnce(&mut ToolOptions), cx: &mut Context<Self>) {
        change(&mut self.settings.tools);
        self.save_settings(cx);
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
