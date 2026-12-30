use crate::main_window::{MainWindow, Secret, key};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use yncorkit_actions::Action;
use yncorkit_scan::{Finding, Status};

impl MainWindow {
    pub fn details(
        &self,
        finding: &Finding,
        windows_message: Option<SharedString>,
        cx: &mut Context<Self>,
    ) -> Div {
        let steps = self.finding_text(finding, |text| &text.steps);
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .pl(px(50.))
            .pr(px(18.))
            .pb(px(16.))
            .text_size(font_size(13.))
            .child(self.finding_text(finding, |text| &text.description))
            .children(
                steps
                    .lines()
                    .map(|step| div().child(SharedString::from(step.to_owned()))),
            )
            .children(self.repair_button(finding, cx))
            .children(windows_message.map(|content| self.windows_box(content)))
            .children(self.record_line(finding, cx))
    }

    fn repair_button(&self, finding: &Finding, cx: &mut Context<Self>) -> Option<Div> {
        let action = Action::repair_of(&finding.name);
        let action = action.filter(|_| finding.status == Status::Fixable)?;
        let running = self.jobs.is_running(action);
        let name = self.text(if running { "tools.running" } else { "button.repair" });
        let repair = button("repair", ButtonKind::Accent, Some(icon!("solve")), name)
            .when(running, |button| button.opacity(0.5))
            .when(!running, |button| {
                button.on_click(cx.listener(move |this, _, window, cx| {
                    this.choose_action(action, window, cx);
                }))
            });
        Some(div().flex().child(repair))
    }

    fn windows_box(&self, content: SharedString) -> Div {
        div()
            .p(px(10.))
            .rounded(corner_size(6.))
            .bg(shade(0x0f))
            .child(muted(12.).child(self.text("warnings.windows_says")))
            .child(div().text_size(font_size(12.5)).child(content))
    }

    fn record_line(&self, finding: &Finding, cx: &mut Context<Self>) -> Option<Div> {
        let record = finding.record.as_ref()?;
        if self.streaming() {
            return Some(muted(12.).child(self.text("privacy.hidden_while_streaming")));
        }
        let secret = Secret::Record(key(finding));
        let Some(source) = self.revealed_text(&secret, &record.source) else {
            let show = link("show_record", self.text("warnings.show_record")).on_click(
                cx.listener(move |this, _, window, cx| {
                    this.ask_to_reveal(secret.clone(), window, cx);
                }),
            );
            return Some(div().flex().child(show));
        };
        let address = format!("{} • {source} • {}", record.channel, record.event_id);
        let text = self.text("warnings.record").replace("{address}", &address);
        Some(muted(12.).child(text))
    }
}
