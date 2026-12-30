use crate::language::{format_count, format_size, format_time};
use crate::main_window::{MainWindow, Page};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use yncorkit_performance::{Check, Measurement, ProgramUse, State, Topic, Value};

const NARROW: f32 = 1280.;

fn topic_icon(topic: Topic) -> Svg {
    match topic {
        Topic::Processor => icon!("chip"),
        Topic::Memory => icon!("memory"),
        Topic::DiskBusy => icon!("pulse"),
        Topic::DiskSpace | Topic::DiskType => icon!("disk"),
        Topic::Power => icon!("battery"),
        Topic::Uptime => icon!("clock"),
        Topic::Startup => icon!("fast"),
    }
}

fn state_style(state: State) -> (&'static str, u32) {
    match state {
        State::Fine => ("fine", good_color()),
        State::Attention => ("attention", caution_color()),
        State::Slow => ("slow", alert_color()),
    }
}

fn level_of(check: &Check, measured: &Measurement) -> Option<f32> {
    match (check.topic, check.value) {
        (Topic::DiskSpace, Value::Size(free)) => {
            let total = measured.disk_size.filter(|total| *total > 0)?;
            Some(1. - free as f32 / total as f32)
        }
        (Topic::Processor | Topic::Memory | Topic::DiskBusy, Value::Percent(percent)) => {
            Some(percent as f32 / 100.)
        }
        _ => None,
    }
}

impl MainWindow {
    pub fn performance_page(
        &self,
        area: Stateful<Div>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let area = area.child(self.performance_heading(cx));
        let Some(measured) = &self.performance.measured else {
            return area.child(self.first_measuring());
        };
        let is_narrow = window.viewport_size().width < px(NARROW);
        let mut checks = measured.checks();
        let summary = self.performance_summary(&checks);
        checks.sort_by_key(|check| Topic::ALL.iter().position(|topic| *topic == check.topic));
        let (levels, others): (Vec<_>, Vec<_>) =
            checks.iter().partition(|check| level_of(check, measured).is_some());
        let levels: Vec<_> =
            levels.into_iter().map(|check| self.level_card(check, measured, cx)).collect();
        let others: Vec<_> = others.into_iter().map(|check| self.fact_card(check, cx)).collect();
        let columns = if is_narrow { 2 } else { 4 };
        area.child(summary)
            .child(div().grid().grid_cols(columns).flex_shrink_0().gap(px(14.)).children(levels))
            .child(div().grid().grid_cols(2).flex_shrink_0().gap(px(14.)).children(others))
            .children(self.program_list(measured))
    }

    fn performance_heading(&self, cx: &mut Context<Self>) -> Div {
        let measuring = self.performance.is_measuring();
        let name = if measuring { "performance.wait" } else { "performance.again" };
        let again = button("measure", ButtonKind::Primary, Some(icon!("refresh")), self.text(name))
            .when(measuring, |button| button.opacity(0.5))
            .when(!measuring, |button| {
                button.on_click(cx.listener(|this, _, _, cx| this.measure_performance(cx)))
            });
        page_heading(
            self.text("performance.title"),
            self.text("performance.description"),
            div().child(again),
        )
    }

    fn first_measuring(&self) -> Div {
        panel()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(15.))
            .p(px(20.))
            .child(icon_tile(icon!("gauge"), 48.))
            .child(title(15., self.text("performance.measuring")))
    }

    fn performance_summary(&self, checks: &[Check]) -> Div {
        let with_state = |state| checks.iter().filter(move |check| check.state == state);
        let names: Vec<_> = with_state(State::Slow)
            .map(|check| self.text(&format!("performance.{}.title", check.topic.name())))
            .collect();
        let count = with_state(State::Attention).count();
        let (state, heading) = if !names.is_empty() {
            let text = self.text("performance.found").replace("{names}", &names.join(", "));
            (State::Slow, text.into())
        } else if count > 0 {
            (State::Attention, self.counted_text("performance.points", count))
        } else {
            (State::Fine, self.text("performance.nothing"))
        };
        let color = state_style(state).1;
        let badges = [State::Slow, State::Attention, State::Fine].into_iter().filter_map(|state| {
            let (name, color) = state_style(state);
            let count = with_state(state).count();
            let text = format!("{} ({count})", self.text(&format!("performance.state.{name}")));
            (count > 0).then(|| badge(color, None, text.into()))
        });
        let time = self.performance.time.map(|time| {
            let time = format_time(&self.translation, time);
            SharedString::from(self.text("performance.measured_at").replace("{time}", &time))
        });
        let mark = div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .size(px(54.))
            .rounded_full()
            .border_1()
            .border_color(faded(color, 0x80))
            .bg(faded(color, 0x1c))
            .shadow(glow(color, 0x38, 14.))
            .child(icon!("gauge").size(px(27.)).text_color(rgb(color)));
        panel()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(16.))
            .px(px(20.))
            .py(px(16.))
            .border_color(faded(color, 0x70))
            .child(mark)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(4.))
                    .child(title(17., heading))
                    .child(muted(12.5).child(self.text("performance.moment"))),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_shrink_0()
                    .items_end()
                    .gap(px(8.))
                    .child(div().flex().gap(px(7.)).children(badges))
                    .children(time.map(|time| muted(12.).child(time))),
            )
    }

    fn level_card(&self, check: &Check, measured: &Measurement, cx: &mut Context<Self>) -> Div {
        let topic = check.topic.name();
        let (state, color) = state_style(check.state);
        let value = self.check_value(check.value).unwrap_or_default();
        panel()
            .flex()
            .flex_col()
            .min_w_0()
            .gap(px(11.))
            .p(px(16.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .child(icon_tile(topic_icon(check.topic), 38.))
                    .child(badge(color, None, self.text(&format!("performance.state.{state}")))),
            )
            .child(
                div()
                    .min_w_0()
                    .child(muted(12.5).truncate().child(self.text(&format!("performance.{topic}.title"))))
                    .child(title(25., value).truncate()),
            )
            .child(meter(level_of(check, measured).unwrap_or_default(), color))
            .children(self.share_text(check.topic, measured).map(|text| muted(12.).child(text)))
            .child(muted(12.5).child(self.text(&format!("performance.{topic}.{state}"))))
            .children(self.check_link(check, cx).map(|link| div().flex().child(link)))
    }

    fn share_text(&self, topic: Topic, measured: &Measurement) -> Option<SharedString> {
        let (used, total) = match topic {
            Topic::Memory => measured.memory_size?,
            Topic::DiskSpace => {
                let total = measured.disk_size?;
                (total.saturating_sub(measured.disk_free?), total)
            }
            _ => return None,
        };
        let text = self
            .text("performance.share")
            .replace("{used}", &format_size(&self.translation, used))
            .replace("{total}", &format_size(&self.translation, total));
        Some(text.into())
    }

    fn fact_card(&self, check: &Check, cx: &mut Context<Self>) -> Div {
        let topic = check.topic.name();
        let (state, color) = state_style(check.state);
        let value = self.check_value(check.value);
        let heading = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(title(14., self.text(&format!("performance.{topic}.title"))).min_w_0().truncate())
            .children(value.map(|value| {
                title(14., value).flex_shrink_0().text_color(rgb(color))
            }));
        panel()
            .flex()
            .items_center()
            .min_w_0()
            .gap(px(13.))
            .p(px(14.))
            .child(icon_tile(topic_icon(check.topic), 38.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(3.))
                    .child(heading)
                    .child(muted(12.5).child(self.text(&format!("performance.{topic}.{state}")))),
            )
            .children(self.check_link(check, cx))
            .child(div().flex_shrink_0().size(px(9.)).rounded_full().bg(rgb(color)))
    }

    fn check_link(&self, check: &Check, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let (page, name) = match check.topic {
            Topic::DiskSpace => (Page::Cleanup, "performance.open_cleanup"),
            Topic::Startup => (Page::Startup, "performance.open_startup"),
            _ => return None,
        };
        (check.state != State::Fine && self.is_offered(page)).then(|| {
            button(check.topic.name(), ButtonKind::Plain, None, self.text(name))
                .flex_shrink_0()
                .on_click(cx.listener(move |this, _, _, cx| this.go_to(page, cx)))
        })
    }

    fn check_value(&self, value: Value) -> Option<SharedString> {
        match value {
            Value::Percent(percent) => Some(self.counted_text("system.percent", percent)),
            Value::Size(size) => Some(format_size(&self.translation, size).into()),
            Value::Days(days) => Some(self.counted_text("performance.days", days as usize)),
            Value::Count(count) => Some(format_count(&self.translation, count).into()),
            Value::Nothing => None,
        }
    }

    fn program_list(&self, measured: &Measurement) -> Option<Div> {
        if measured.programs.is_empty() {
            return None;
        }
        let list = if self.streaming() {
            let text = self.text("privacy.hidden_while_streaming");
            panel().p(px(18.)).child(muted(13.).child(text))
        } else {
            let rows = measured.programs.iter().enumerate();
            panel().children(rows.map(|(index, program)| self.program_row(program, measured, index == 0)))
        };
        Some(
            div()
                .flex()
                .flex_col()
                .flex_shrink_0()
                .gap(px(9.))
                .child(title(16., self.text("performance.programs")))
                .child(list),
        )
    }

    fn program_row(&self, program: &ProgramUse, measured: &Measurement, first: bool) -> Div {
        let total = measured.memory_size.map_or(0, |(_, total)| total);
        let share = if total > 0 { program.memory as f32 / total as f32 } else { 0. };
        let percent = self.counted_text("system.percent", (program.processor * 100.).round() as usize);
        let size = SharedString::from(format_size(&self.translation, program.memory));
        let measure = |name, value: SharedString, part, color| {
            div()
                .flex()
                .flex_col()
                .flex_shrink_0()
                .w(px(170.))
                .gap(px(6.))
                .child(
                    muted(12.)
                        .flex()
                        .justify_between()
                        .child(self.text(name))
                        .child(div().text_color(rgb(text_color())).child(value)),
                )
                .child(meter(part, color))
        };
        list_row(first)
            .gap(px(22.))
            .min_h(px(54.))
            .child(title(13.5, program.name.clone().into()).flex_1().min_w_0().truncate())
            .child(measure("system.processor", percent, program.processor, good_color()))
            .child(measure("system.memory", size, share, highlight_color()))
    }
}
