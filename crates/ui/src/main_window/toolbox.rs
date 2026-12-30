use crate::feature::Feature;
use crate::module::{Category, Module};
use crate::wheel::Tool;
use gpui::*;
use super::{MainWindow, Page};
use yncorkit_actions::Action;
use yncorkit_platform::disk::{disk_space, windows_drive};
use yncorkit_platform::process::own_use;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum ToolOrder {
    #[default]
    Usual,
    Name,
    OnFirst,
}

impl ToolOrder {
    pub const ALL: [Self; 3] = [Self::Usual, Self::Name, Self::OnFirst];

    pub fn name(self) -> &'static str {
        match self {
            Self::Usual => "usual",
            Self::Name => "name",
            Self::OnFirst => "on_first",
        }
    }
}

#[derive(Default)]
pub struct Toolbox {
    pub category: Option<Category>,
    pub shows_on: Option<bool>,
    pub order: ToolOrder,
    pub is_order_open: bool,
    pub free: Option<u64>,
    pub memory: Option<u64>,
    reading: Option<Task<()>>,
}

impl Toolbox {
    pub fn forget_filters(&mut self) {
        let (free, memory) = (self.free, self.memory);
        *self = Self { free, memory, ..Self::default() };
    }

    pub fn is_reading(&self) -> bool {
        self.reading.is_some()
    }
}

impl MainWindow {
    pub fn is_on(&self, module: Module) -> bool {
        if module == Module::Recorder {
            return self.has(Feature::Recorder);
        }
        if module == Module::Taskbar {
            return self.settings.taskbar.is_wanted();
        }
        !module.can_close() || !self.settings.closed_tools.contains(&module)
    }

    pub fn allows(&self, action: Action) -> bool {
        Module::of_action(action).is_none_or(|module| self.is_on(module))
    }

    pub fn is_turned_off(&self, tool: Tool) -> bool {
        let modules = Module::all_of(tool);
        !modules.is_empty() && !modules.into_iter().any(|module| self.is_on(module))
    }

    pub fn is_busy(&self, module: Module) -> bool {
        match module.action() {
            Some(action) => self.jobs.is_running(action),
            None if module == Module::Recorder => self.filming.is_working(),
            None => {
                let cleanup = self.cleanup.as_ref();
                module == Module::Cleanup && cleanup.is_some_and(|cleanup| cleanup.cleaning.is_some())
            }
        }
    }

    pub fn toggle_module(&mut self, module: Module, cx: &mut Context<Self>) {
        if !module.can_close() || self.is_busy(module) {
            return;
        }
        if module == Module::Recorder {
            return self.toggle_feature(Feature::Recorder, cx);
        }
        if module == Module::Taskbar {
            return if self.is_on(module) { self.close_drawn(cx) } else { self.toggle_taskbar(true, cx) };
        }
        if self.is_on(module) {
            self.settings.closed_tools.push(module);
        } else {
            self.settings.closed_tools.retain(|closed| *closed != module);
        }
        self.save_settings(cx);
        cx.notify();
    }

    pub fn turn_on_all(&mut self, cx: &mut Context<Self>) {
        self.settings.closed_tools.clear();
        if !self.has(Feature::Recorder) {
            self.toggle_feature(Feature::Recorder, cx);
        }
        self.save_settings(cx);
        cx.notify();
    }

    pub fn open_tools_of(&mut self, category: Category, cx: &mut Context<Self>) {
        self.go_to(Page::Tools, cx);
        self.toolbox.category = Some(category);
    }

    pub fn change_toolbox(&mut self, change: impl FnOnce(&mut Toolbox), cx: &mut Context<Self>) {
        change(&mut self.toolbox);
        cx.notify();
    }

    pub fn refresh_tools(&mut self, cx: &mut Context<Self>) {
        let job = cx.background_spawn(async {
            (disk_space(&windows_drive()).ok().map(|space| space.free), own_use().map(|found| found.memory))
        });
        self.toolbox.reading = Some(cx.spawn(async move |this, cx| {
            let (free, memory) = job.await;
            let _ = this.update(cx, |this, cx| {
                this.toolbox.free = free;
                this.toolbox.memory = memory;
                this.toolbox.reading = None;
                cx.notify();
            });
        }));
        if self.is_on(Module::Startup) {
            self.read_startup(cx);
        }
        cx.notify();
    }
}
