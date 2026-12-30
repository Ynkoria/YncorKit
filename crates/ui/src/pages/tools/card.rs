use crate::language::{format_count, format_size, format_time};
use crate::main_window::MainWindow;
use crate::module::Module;
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use yncorkit_performance::State;
use yncorkit_platform::disk::windows_drive;

const DISPLAY_KEYS: &str = "Win + Ctrl + Shift + B";

impl MainWindow {
    pub fn module_texts(&self, module: Module) -> [SharedString; 2] {
        let name = module.name();
        let description = match module {
            Module::Scan => self.text("module.scan_description"),
            Module::Speed => self.text("shortcut.speed.description"),
            Module::Performance | Module::Startup => self.text(&format!("{name}.description")),
            Module::Recorder => self.text("plugins.recorder_description"),
            Module::Taskbar => self.text("taskbar.description"),
            Module::Cleanup => match self.plugins.first() {
                Some(plugin) => self.plugin_text(plugin, "description"),
                None => self.text("shortcut.cleaning.description"),
            },
            _ => self.text(&format!("tool.{name}.description")),
        };
        [self.text(&format!("module.{name}")), description]
    }

    pub fn module_card(&self, module: Module, cx: &mut Context<Self>) -> Div {
        let is_on = self.is_on(module);
        let [heading, description] = self.module_texts(module);
        let toggle = module.can_close().then(|| {
            let is_busy = self.is_busy(module);
            switch(("switch", module as usize), is_on, heading.clone())
                .when(is_busy, |switch| switch.opacity(0.5).tab_stop(false))
                .when(!is_busy, |switch| {
                    switch.on_click(cx.listener(move |this, _, _, cx| this.toggle_module(module, cx)))
                })
        });
        let texts = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(px(3.))
            .child(title(15., heading).truncate())
            .child(self.module_state(module));
        let top = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(icon_tile(module.icon(), 42.))
            .child(texts)
            .children(toggle.map(|toggle| toggle.mb(px(18.))));
        let undo = module.action().and_then(|action| self.undo_button(action, cx));
        let (details, color) = self.module_details(module);
        let bottom = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .pt(px(10.))
            .border_t_1()
            .border_color(line_color())
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(font_size(12.))
                    .text_color(rgb(color))
                    .line_clamp(2)
                    .child(details),
            )
            .children(undo)
            .child(self.module_button(module, cx));
        let dim = if is_on { 1. } else { 0.5 };
        panel()
            .flex()
            .flex_col()
            .min_w_0()
            .gap(px(12.))
            .p(px(16.))
            .when(is_on, |card| {
                card.hover(|style| style.border_color(faded(highlight_color(), 0x80)))
            })
            .child(top)
            .child(
                muted(13.)
                    .flex_1()
                    .min_h(px(38.))
                    .opacity(dim)
                    .line_clamp(3)
                    .child(description),
            )
            .child(bottom)
    }

    fn module_state(&self, module: Module) -> Div {
        let is_on = self.is_on(module);
        let state = match (module.can_close(), is_on) {
            (false, _) => "module.always_on",
            (_, true) => "module.on",
            _ => "module.off",
        };
        let promise = match module.action() {
            Some(action) => self.text(&format!("risk.{}", self.action_risk(action).level.name())),
            None if module == Module::Cleanup => self.text("module.asks_first"),
            None if matches!(module, Module::Recorder | Module::Taskbar) => self.text("module.stays_here"),
            None => self.text("risk.operation.read"),
        };
        let color = if is_on { good_color() } else { muted_color() };
        muted(12.)
            .flex()
            .items_center()
            .gap(px(6.))
            .min_w_0()
            .child(div().flex_shrink_0().size(px(6.)).rounded_full().bg(rgb(color)))
            .child(div().flex_shrink_0().text_color(rgb(color)).child(self.text(state)))
            .child(div().min_w_0().truncate().child(SharedString::from(format!("• {promise}"))))
    }

    fn module_details(&self, module: Module) -> (SharedString, u32) {
        let quiet = muted_color();
        if module == Module::Taskbar && !self.is_on(module) {
            return (self.text("taskbar.off_details"), quiet);
        }
        if !self.is_on(module) {
            return (self.text("module.off_details"), quiet);
        }
        if let Some(job) = module.action().and_then(|action| self.jobs.latest(action)) {
            let color = if job.is_done() { good_color() } else { alert_color() };
            let text = self.job_text(job);
            if self.is_busy(module) {
                return (text, quiet);
            }
            return (format!("{text} {}", format_time(&self.translation, job.time)).into(), color);
        }
        let text = match module {
            Module::Scan => self.summary_title(),
            Module::Speed => self.text("module.in_browser"),
            Module::Recorder if self.filming.is_active() => self.text("video.recording"),
            Module::Recorder => self.recorder_format().into(),
            Module::Taskbar => self.text("taskbar.on_details"),
            Module::Display => DISPLAY_KEYS.into(),
            Module::Cleanup => self.toolbox.free.map_or_else(SharedString::default, |free| {
                let size = format_size(&self.translation, free);
                let text = self.text("module.free").replace("{size}", &size);
                text.replace("{drive}", &windows_drive()).into()
            }),
            Module::Performance => match &self.performance.measured {
                Some(measured) => {
                    let checks = measured.checks();
                    let found = checks.iter().filter(|check| check.state != State::Fine).count();
                    if found == 0 {
                        self.text("performance.nothing")
                    } else {
                        self.counted_text("performance.points", found)
                    }
                }
                None => self.text("module.not_measured"),
            },
            Module::Startup => match &self.startup.apps {
                Some(apps) => {
                    let count = apps.iter().filter(|app| app.enabled).count();
                    let count = format_count(&self.translation, count);
                    self.text("startup.count").replace("{count}", &count).into()
                }
                None => self.text("startup.reading"),
            },
            _ => self.text("module.not_run"),
        };
        (text, quiet)
    }

    fn module_button(&self, module: Module, cx: &mut Context<Self>) -> Stateful<Div> {
        let is_busy = module.action().is_some() && self.is_busy(module);
        let is_ready = (module == Module::Taskbar || self.is_on(module)) && !is_busy;
        let name = match module {
            _ if is_busy => "tools.running",
            Module::Explorer => "module.restart",
            Module::Display => "startup.again",
            Module::Performance => "module.analyze",
            Module::Startup | Module::Taskbar => "module.manage",
            Module::Scan | Module::Speed | Module::Cleanup | Module::Recorder | Module::StoreDownloads => "tools.open",
            _ => "tools.run",
        };
        let leaves = module.page().is_some() || module == Module::StoreDownloads;
        let arrow = leaves.then(|| icon!("leave").size(px(13.)).text_color(rgb(muted_color())));
        button(("run", module as usize), ButtonKind::Plain, None, self.text(name))
            .children(arrow)
            .when(!is_ready, |button| button.opacity(0.4).tab_stop(false))
            .when(is_ready, |button| {
                button.on_click(cx.listener(move |this, _, window, cx| {
                    if let Some(page) = module.page() {
                        this.go_to(page, cx);
                    } else if let Some(action) = module.action() {
                        this.choose_action(action, window, cx);
                    }
                }))
            })
    }
}
