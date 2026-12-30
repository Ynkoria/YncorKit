use crate::main_window::{Stopwatch, written};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use std::time::Duration;
use super::super::WheelWindow;
use super::{Panel, rows};

const FRAME: Duration = Duration::from_millis(47);

pub fn tick(cx: &mut Context<WheelWindow>) -> Task<()> {
    cx.spawn(async move |this, cx| {
        loop {
            cx.background_executor().timer(FRAME).await;
            let shown = this.update(cx, |this, cx| {
                let main = this.panel.as_ref().map(|panel| panel.main.read(cx));
                if main.is_some_and(|main| main.stopwatch.is_running()) {
                    cx.notify();
                }
            });
            if shown.is_err() {
                return;
            }
        }
    })
}

impl WheelWindow {
    pub fn stopwatch_card(&self, panel: &Panel, cx: &mut Context<Self>) -> Div {
        let main = panel.main.read(cx);
        let watch = &main.stopwatch;
        let only_seconds = main.settings.tools.stopwatch_seconds;
        let is_running = watch.is_running();
        let is_new = watch.total().is_zero();
        let time = written(watch.total(), only_seconds);
        let laps: Vec<_> = watch
            .laps()
            .rev()
            .map(|(number, length, total)| {
                let name = main.counted_text("stopwatch.lap_name", number);
                rows::line()
                    .h(px(36.))
                    .child(title(13.5, name).flex_1())
                    .child(div().text_size(font_size(13.5)).child(written(length, only_seconds)))
                    .child(rows::faint(13.).child(written(total, only_seconds)))
            })
            .collect();
        let heading = rows::heading(main.text("wheel.tool.stopwatch"), Some(main.text("stopwatch.note")));
        let (icon, name) = if is_running {
            (icon!("pause"), "stopwatch.pause")
        } else {
            (icon!("play"), "stopwatch.start")
        };
        let [toggle, lap, reset] = [name, "stopwatch.lap", "stopwatch.reset"].map(|name| main.text(name));
        let toggle = button("toggle_watch", ButtonKind::Accent, Some(icon), toggle);
        let lap = button("lap", ButtonKind::Plain, None, lap);
        let reset = button("reset_watch", ButtonKind::Plain, None, reset);
        let buttons = div()
            .flex()
            .justify_center()
            .gap(px(10.))
            .pb(px(16.))
            .child(toggle.on_click(self.press_watch(Stopwatch::toggle, cx)))
            .when(is_running, |area| area.child(lap.on_click(self.press_watch(Stopwatch::add_lap, cx))))
            .when(!is_running && !is_new, |area| {
                area.child(reset.on_click(self.press_watch(Stopwatch::reset, cx)))
            });
        rows::card()
            .max_h_full()
            .min_h_0()
            .child(heading)
            .child(
                title(44., time.into())
                    .flex_shrink_0()
                    .py(px(10.))
                    .text_center()
                    .text_color(rgb(highlight_color())),
            )
            .child(buttons.flex_shrink_0())
            .child(div().id("laps").flex().flex_col().min_h_0().overflow_y_scroll().children(laps))
    }

    fn press_watch(
        &self,
        press: fn(&mut Stopwatch),
        cx: &mut Context<Self>,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        cx.listener(move |this, _, _, cx| {
            this.with_main(cx, |main, cx| {
                press(&mut main.stopwatch);
                cx.notify();
            });
        })
    }
}
