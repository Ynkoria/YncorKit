use crate::language::{format_count, format_size};
use crate::main_window::MainWindow;
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use std::collections::HashSet;
use yncorkit_startup::{Impact, SETTINGS_PAGE, StartupApp};

impl MainWindow {
    pub fn startup_page(&self, area: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        let area = area.child(self.startup_heading(cx));
        let Some(apps) = &self.startup.apps else {
            return area.child(muted(13.).child(self.text("startup.reading")));
        };
        if self.streaming() {
            let hidden = muted(13.).child(self.text("privacy.hidden_while_streaming"));
            return area.child(self.startup_summary(apps, cx)).child(panel().flex_shrink_0().p(px(18.)).child(hidden));
        }
        let shown = |enabled| {
            let apps = apps.iter().filter(move |app| app.enabled == enabled);
            apps.filter(|app| self.matches_search(&[app.name.clone().into()], cx)).collect()
        };
        let (enabled, disabled): (Vec<_>, Vec<_>) = (shown(true), shown(false));
        let nothing = enabled.is_empty() && disabled.is_empty();
        area.child(self.startup_summary(apps, cx))
            .children(self.startup_group("enabled", &enabled))
            .children(self.startup_group("disabled", &disabled))
            .when(nothing, |area| area.child(self.no_results()))
    }

    fn startup_heading(&self, cx: &mut Context<Self>) -> Div {
        let reading = self.startup.is_reading();
        let again = button("read_startup", ButtonKind::Plain, None, self.text("startup.again"))
            .when(reading, |button| button.opacity(0.5))
            .when(!reading, |button| {
                button.on_click(cx.listener(|this, _, _, cx| this.read_startup(cx)))
            });
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_between()
            .gap_4()
            .child(
                div()
                    .min_w_0()
                    .child(title(22., self.text("startup.title")))
                    .child(muted(13.).child(self.text("startup.description"))),
            )
            .child(again)
    }

    fn startup_summary(&self, apps: &[StartupApp], cx: &mut Context<Self>) -> Div {
        let enabled = apps.iter().filter(|app| app.enabled);
        let count = format_count(&self.translation, enabled.clone().count());
        let used: HashSet<_> = enabled.filter_map(|app| app.usage).collect();
        let memory = used.iter().map(|usage| usage.memory).sum();
        let heading = self.text("startup.count").replace("{count}", &count);
        let memory = self
            .text("startup.total")
            .replace("{size}", &format_size(&self.translation, memory));
        let settings =
            button("startup_settings", ButtonKind::Plain, None, self.text("startup.settings"))
                .on_click(cx.listener(|_, _, _, cx| cx.open_url(SETTINGS_PAGE)));
        panel()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(18.))
            .px(px(18.))
            .py(px(14.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(4.))
                    .child(title(15., heading.into()))
                    .child(div().text_size(font_size(13.)).child(SharedString::from(memory)))
                    .child(muted(12.5).child(self.text("startup.advice")))
                    .child(muted(12.5).child(self.text("startup.estimate"))),
            )
            .child(settings)
    }

    fn startup_group(&self, name: &str, apps: &[&StartupApp]) -> Option<Div> {
        let rows = apps.iter().enumerate().map(|(index, app)| self.startup_row(app, index == 0));
        (!apps.is_empty()).then(|| {
            div()
                .flex()
                .flex_col()
                .flex_shrink_0()
                .gap(px(8.))
                .child(title(15., self.text(&format!("startup.{name}"))))
                .child(panel().children(rows))
        })
    }

    fn startup_row(&self, app: &StartupApp, first: bool) -> Div {
        let usage = app.usage.filter(|_| app.enabled);
        let description = match usage {
            Some(usage) => {
                let size = format_size(&self.translation, usage.memory);
                let name = if usage.is_busy() { "startup.busy" } else { "startup.memory" };
                Some(self.text(name).replace("{size}", &size).into())
            }
            None => app.enabled.then(|| self.text("startup.not_running")),
        };
        list_row(first)
            .min_h(px(46.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(title(14., app.name.clone().into()).truncate())
                    .children(description.map(|text: SharedString| muted(12.5).child(text))),
            )
            .children(usage.map(|usage| self.impact_badge(usage.impact())))
    }

    fn impact_badge(&self, impact: Impact) -> Div {
        let color = match impact {
            Impact::Low => good_color(),
            Impact::Medium => caution_color(),
            Impact::High => alert_color(),
        };
        badge(color, None, self.text(&format!("startup.impact.{}", impact.name())))
    }
}
