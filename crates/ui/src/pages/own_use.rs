use crate::language::{format_count, format_number, format_size};
use crate::main_window::{MainWindow, Moment, Page, SECONDS, written};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;

const LEAST_PROCESSOR: f32 = 0.02;
const ROOM: f32 = 1.25;

#[derive(Clone, Copy)]
enum Kind {
    Processor,
    Memory,
}

impl MainWindow {
    pub fn own_use_card(&self, cx: &mut Context<Self>) -> Div {
        let details = self.is_offered(Page::Developer).then(|| {
            button("own_use_details", ButtonKind::Plain, None, self.text("own_use.details"))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.go_to(Page::Developer, cx);
                    this.show_own_use(true, cx);
                }))
        });
        let heading = div()
            .flex()
            .items_center()
            .gap(px(13.))
            .child(icon_tile(icon!("pulse"), 40.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(title(15., self.text("own_use.title")))
                    .child(muted(12.5).child(self.text("own_use.description"))),
            )
            .children(details);
        panel()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(14.))
            .p(px(18.))
            .child(heading)
            .children(self.work_note())
            .child(self.use_charts(72.))
    }

    pub fn own_use_page(&self, area: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        let back = button("own_use_back", ButtonKind::Plain, Some(icon!("back")), self.text("own_use.back"))
            .on_click(cx.listener(|this, _, _, cx| this.show_own_use(false, cx)));
        let heading = page_heading(
            self.text("own_use.title"),
            self.text("own_use.description"),
            div().child(back),
        );
        area.child(heading)
            .children(self.work_note())
            .child(self.use_charts(180.))
            .child(self.use_numbers())
            .child(muted(12.5).flex_shrink_0().child(self.text("own_use.reserved_details")))
    }

    fn work_note(&self) -> Option<Div> {
        let work = self.heavy_work()?;
        let color = caution_color();
        Some(
            div()
                .flex()
                .flex_shrink_0()
                .items_center()
                .gap(px(10.))
                .px(px(13.))
                .py(px(9.))
                .rounded(corner_size(9.))
                .border_1()
                .border_color(faded(color, 0x66))
                .bg(faded(color, 0x18))
                .child(icon!("info").flex_shrink_0().size(px(17.)).text_color(rgb(color)))
                .child(
                    div()
                        .min_w_0()
                        .text_size(font_size(13.))
                        .child(self.text(&format!("own_use.{work}"))),
                ),
        )
    }

    fn use_charts(&self, height: f32) -> Div {
        let charts = [Kind::Memory, Kind::Processor].map(|kind| self.use_chart(kind, height));
        div().flex().flex_shrink_0().gap(px(14.)).children(charts)
    }

    fn use_chart(&self, kind: Kind, height: f32) -> Div {
        let monitor = &self.monitor;
        let most = monitor.most();
        let of = |moment: Moment| match kind {
            Kind::Processor => moment.processor,
            Kind::Memory => moment.memory as f32,
        };
        let shown = |value: f32| match kind {
            Kind::Processor => self.fine_percent(value),
            Kind::Memory => format_size(&self.translation, value as u64).into(),
        };
        let least = if matches!(kind, Kind::Processor) { LEAST_PROCESSOR } else { 1. };
        let top = most.map_or(least, |most| (of(most) * ROOM).max(least)).min(match kind {
            Kind::Processor => 1.,
            Kind::Memory => f32::MAX,
        });
        let parts = monitor.moments.iter().map(|moment| of(*moment) / top).collect();
        let (name, icon, color) = match kind {
            Kind::Processor => ("system.processor", icon!("chip"), good_color()),
            Kind::Memory => ("system.memory", icon!("memory"), highlight_color()),
        };
        let now = monitor.moments.back().map_or_else(|| self.text("system.unknown"), |now| shown(of(*now)));
        let most = most.map(|most| {
            SharedString::from(self.text("own_use.most").replace("{value}", &shown(of(most))))
        });
        let heading = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(icon.flex_shrink_0().size(px(17.)).text_color(rgb(color)))
            .child(muted(13.).flex_1().min_w_0().truncate().child(self.text(name)))
            .child(title(19., now).flex_shrink_0());
        let notes = muted(11.5)
            .flex()
            .justify_between()
            .gap(px(8.))
            .child(div().truncate().child(self.counted_text("own_use.span", SECONDS)))
            .children(most.map(|most| div().flex_shrink_0().child(most)));
        div()
            .flex()
            .flex_col()
            .flex_1()
            .flex_basis(px(0.))
            .min_w_0()
            .gap(px(9.))
            .p(px(13.))
            .rounded(corner_size(11.))
            .border_1()
            .border_color(line_color())
            .bg(shade(0x07))
            .child(heading)
            .child(history_chart(parts, SECONDS, color).h(px(height)))
            .child(notes)
    }

    fn use_numbers(&self) -> Div {
        let now = self.monitor.now;
        let unknown = || self.text("system.unknown");
        let size = |bytes| SharedString::from(format_size(&self.translation, bytes));
        let count = |count| SharedString::from(format_count(&self.translation, count));
        let numbers = [
            ("reserved", icon!("memory"), now.map(|now| size(now.reserved))),
            ("usual", icon!("chip"), self.monitor.usual_processor().map(|part| self.fine_percent(part))),
            ("open_for", icon!("clock"), now.map(|now| written(now.age, true).into())),
            ("processor_time", icon!("stopwatch"), now.map(|now| written(now.processor, true).into())),
            ("handles", icon!("box"), now.map(|now| count(now.handles as usize))),
        ];
        div().flex().flex_shrink_0().gap(px(12.)).children(numbers.map(|(name, icon, value)| {
            panel()
                .flex()
                .flex_col()
                .flex_1()
                .flex_basis(px(0.))
                .min_w_0()
                .gap(px(7.))
                .p(px(14.))
                .child(icon.size(px(18.)).text_color(rgb(highlight_color())))
                .child(title(16., value.unwrap_or_else(unknown)))
                .child(muted(12.).child(self.text(&format!("own_use.{name}"))))
        }))
    }

    fn fine_percent(&self, part: f32) -> SharedString {
        let percent = f64::from(part) * 100.;
        let number = format_number(&self.translation, percent);
        self.text("system.percent").replace("{count}", &number).into()
    }
}
