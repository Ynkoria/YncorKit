use crate::language::format_size;
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use std::time::Duration;
use super::super::WheelWindow;
use super::{Panel, rows};
use yncorkit_platform::disk::{DiskSpace, disk_space, windows_drive};
use yncorkit_platform::load::{
    Battery, Memory, ProcessorTimes, battery, memory, time_since_start,
};

const FIRST_PAUSE: Duration = Duration::from_millis(300);

#[derive(Default)]
pub struct System {
    processor: Option<f32>,
    memory: Option<Memory>,
    disk: Option<DiskSpace>,
    battery: Option<Battery>,
    _reading: Option<Task<()>>,
}

impl System {
    pub fn start(seconds: u64, cx: &mut Context<WheelWindow>) -> Self {
        let mut system = Self::default();
        let mut earlier = ProcessorTimes::read().ok();
        system.read_rest();
        system._reading = Some(cx.spawn(async move |this, cx| {
            let mut pause = FIRST_PAUSE;
            loop {
                cx.background_executor().timer(pause).await;
                pause = Duration::from_secs(seconds.clamp(1, 60));
                let now = ProcessorTimes::read().ok();
                let used = now.zip(earlier).and_then(|(now, earlier)| now.use_since(earlier));
                earlier = now;
                let shown = this.update(cx, |this, cx| {
                    if let Some(panel) = &mut this.panel {
                        panel.system.processor = used;
                        panel.system.read_rest();
                        cx.notify();
                    }
                });
                if shown.is_err() {
                    return;
                }
            }
        }));
        system
    }

    fn read_rest(&mut self) {
        self.memory = memory().ok();
        self.disk = disk_space(&windows_drive()).ok();
        self.battery = battery();
    }
}

impl WheelWindow {
    pub fn system_card(&self, panel: &Panel, cx: &mut Context<Self>) -> Div {
        let main = panel.main.read(cx);
        let system = &panel.system;
        let unknown = main.text("system.unknown");
        let amount = |used: u64, total: u64| {
            let [used, total] = [used, total].map(|size| format_size(&main.translation, size));
            (used, total)
        };
        let processor = system.processor.map(|part| (part, String::new()));
        let memory = system.memory.map(|memory| {
            let (used, total) = amount(memory.used, memory.total);
            (memory.used as f32 / memory.total as f32, format!("{used} / {total}"))
        });
        let disk = system.disk.filter(|disk| disk.total > 0).map(|disk| {
            let used = disk.total - disk.free;
            let (used_text, total) = amount(used, disk.total);
            (used as f32 / disk.total as f32, format!("{used_text} / {total}"))
        });
        let drive = main.text("system.disk").replace("{drive}", &windows_drive());
        let battery = system.battery.map(|battery| {
            let state = if battery.plugged_in { "system.plugged_in" } else { "system.on_battery" };
            let part = f32::from(battery.percent) / 100.;
            (icon!("battery"), main.text("system.battery"), Some((part, main.text(state).to_string())))
        });
        let parts = [
            (icon!("chip"), main.text("system.processor"), processor),
            (icon!("memory"), main.text("system.memory"), memory),
            (icon!("disk"), drive.into(), disk),
        ];
        let minutes = time_since_start().as_secs() / 60;
        let running = main
            .text("system.running")
            .replace("{days}", &(minutes / 1440).to_string())
            .replace("{hours}", &(minutes / 60 % 24).to_string())
            .replace("{minutes}", &(minutes % 60).to_string());
        rows::card()
            .child(rows::heading(main.text("wheel.tool.system"), None))
            .children(parts.into_iter().chain(battery).map(|(icon, name, value)| {
                let percent = value.as_ref().map_or(unknown.clone(), |(part, _)| {
                    main.counted_text("system.percent", (part * 100.).round() as usize)
                });
                self.system_row(icon, name, value.unwrap_or_default(), percent)
            }))
            .child(rows::note(running.into()))
    }

    fn system_row(
        &self,
        icon: Svg,
        name: SharedString,
        (part, details): (f32, String),
        percent: SharedString,
    ) -> Div {
        let color = self.light();
        let used = linear_gradient(
            90.,
            linear_color_stop(faded(color, 0xa0), 0.),
            linear_color_stop(rgb(color), 1.),
        );
        let bar = div()
            .h(px(6.))
            .rounded_full()
            .bg(rgb(tone(0x37373b)))
            .child(div().h_full().w(relative(part.clamp(0., 1.))).rounded_full().bg(used));
        rows::line()
            .child(icon.flex_shrink_0().size(px(20.)).text_color(rgb(color)))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .gap(px(5.))
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .child(title(13.5, name))
                            .child(rows::faint(12.5).child(details)),
                    )
                    .child(bar),
            )
            .child(title(14., percent).w(px(52.)).text_right())
    }
}
