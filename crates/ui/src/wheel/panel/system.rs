use crate::language::format_size;
use crate::style::*;
use gpui::*;
use super::heat::{Warmth, heat_rows};
use std::time::Duration;
use super::super::WheelWindow;
use super::graph::{Series, graph};
use super::{Panel, rows};
use yncorkit_platform::disk::{DiskSpace, disk_space, windows_drive};
use yncorkit_platform::heat::read_heat;
use yncorkit_platform::load::{
    Battery, Memory, ProcessorTimes, battery, memory, time_since_start,
};

const FIRST_PAUSE: Duration = Duration::from_millis(300);
const GRAPH_HEIGHT: f32 = 74.;

#[derive(Default)]
pub struct System {
    processor: Series,
    memory_use: Series,
    memory: Option<Memory>,
    disk: Option<DiskSpace>,
    battery: Option<Battery>,
    pub shows_heat: bool,
    pub warmth: Warmth,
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
                let shows_heat = this.read_with(cx, |this, _| {
                    this.panel.as_ref().is_some_and(|panel| panel.system.shows_heat)
                });
                let heat = match shows_heat {
                    Ok(true) => Some(cx.background_spawn(async { read_heat() }).await),
                    _ => None,
                };
                let shown = this.update(cx, |this, cx| {
                    if let Some(panel) = &mut this.panel {
                        if let Some(used) = used {
                            panel.system.processor.add(used);
                        }
                        panel.system.read_rest();
                        if let Some(heat) = heat {
                            panel.system.warmth.add(heat);
                        }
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
        if let Some(memory) = self.memory {
            self.memory_use.add(memory.used as f32 / memory.total as f32);
        }
        self.disk = disk_space(&windows_drive()).ok();
        self.battery = battery();
    }
}

impl WheelWindow {
    pub fn system_card(&self, panel: &Panel, cx: &mut Context<Self>) -> Div {
        let color = self.light();
        let main = panel.main.read(cx);
        let system = &panel.system;
        if system.shows_heat {
            let parts = heat_rows(system, main, color);
            let heading = self.system_heading(panel, None, cx);
            return rows::card().child(heading).children(parts).pb(px(5.));
        }
        let unknown = main.text("system.unknown");
        let percent = |part: f32| main.counted_text("system.percent", (part * 100.).round() as usize);
        let amount = |used: u64, total: u64| {
            let [used, total] = [used, total].map(|size| format_size(&main.translation, size));
            SharedString::from(format!("{used} / {total}"))
        };
        let memory = system.memory.map(|memory| amount(memory.used, memory.total));
        let tiles = [
            (icon!("chip"), "system.processor", &system.processor, None, color),
            (icon!("memory"), "system.memory", &system.memory_use, memory, accent_color()),
        ];
        let tiles = tiles.map(|(icon, name, series, details, line)| {
            let value = series.latest().map_or(unknown.clone(), percent);
            let name = div()
                .flex()
                .items_center()
                .gap(px(7.))
                .child(icon.flex_shrink_0().size(px(17.)).text_color(rgb(color)))
                .child(title(13., main.text(name)).truncate());
            let numbers = div()
                .flex()
                .items_baseline()
                .justify_between()
                .child(title(24., value))
                .children(details.map(|text| rows::faint(11.5).truncate().child(text)));
            rows::tile()
                .child(name)
                .child(numbers)
                .child(div().h(px(GRAPH_HEIGHT)).mt(px(6.)).child(graph(series.clone(), 1., line)))
        });
        let disk = system.disk.filter(|disk| disk.total > 0).map(|disk| {
            let used = disk.total - disk.free;
            let part = used as f32 / disk.total as f32;
            let name = main.text("system.disk").replace("{drive}", &windows_drive());
            let details = format!("{} • {}", amount(used, disk.total), percent(part));
            rows::measured(icon!("disk"), color, name.into(), details.into(), part)
        });
        let battery = system.battery.map(|battery| {
            let state = if battery.plugged_in { "system.plugged_in" } else { "system.on_battery" };
            let part = f32::from(battery.percent) / 100.;
            let details = format!("{} • {}", main.text(state), percent(part));
            rows::measured(icon!("battery"), color, main.text("system.battery"), details.into(), part)
        });
        let minutes = time_since_start().as_secs() / 60;
        let running = main
            .text("system.running")
            .replace("{days}", &(minutes / 1440).to_string())
            .replace("{hours}", &(minutes / 60 % 24).to_string())
            .replace("{minutes}", &(minutes % 60).to_string());
        rows::card()
            .child(self.system_heading(panel, Some(running.into()), cx))
            .child(rows::tiles().children(tiles))
            .children(disk)
            .children(battery)
            .pb(px(5.))
    }
    fn system_heading(
        &self,
        panel: &Panel,
        details: Option<SharedString>,
        cx: &mut Context<Self>,
    ) -> Div {
        let main = panel.main.read(cx);
        let shows_heat = panel.system.shows_heat;
        let heading = rows::heading(
            main.text("wheel.tool.system"),
            details.or_else(|| Some(main.text("system.heat_note"))),
        );
        let tabs = [
            (icon!("pulse"), "system.usage", false),
            (icon!("heat"), "system.heat", true),
        ];
        let tabs = tabs.map(|(icon, name, is_heat)| {
            let is_used = is_heat == shows_heat;
            let tab = segment(name, Some(icon), main.text(name), is_used, highlight_color());
            tab.on_click(cx.listener(move |this, _, _, cx| this.show_heat(is_heat, cx)))
        });
        heading.child(segments().flex_shrink_0().children(tabs))
    }

    fn show_heat(&mut self, shows_heat: bool, cx: &mut Context<Self>) {
        let Some(panel) = &mut self.panel else {
            return;
        };
        panel.system.shows_heat = shows_heat;
        cx.notify();
        if !shows_heat {
            return;
        }
        let reading = cx.background_spawn(async { read_heat() });
        cx.spawn(async move |this, cx| {
            let heat = reading.await;
            let _ = this.update(cx, |this, cx| {
                if let Some(panel) = &mut this.panel {
                    panel.system.warmth.add(heat);
                    cx.notify();
                }
            });
        })
        .detach();
    }
}
