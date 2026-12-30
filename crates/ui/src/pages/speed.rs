use crate::main_window::{Approval, Connection, MainWindow, Secret};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use yncorkit_actions::Action;
use yncorkit_connection::Cause;

impl MainWindow {
    pub fn speed_page(&self, area: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        area.child(title(22., self.text("speed.title")))
            .child(
                panel()
                    .flex_shrink_0()
                    .child(self.speed_test_row(cx))
                    .child(self.check_row(cx)),
            )
            .children(self.check_result(cx))
            .children(self.cause_list())
    }

    fn speed_test_row(&self, cx: &mut Context<Self>) -> Div {
        let open = button("speed_test", ButtonKind::Accent, None, self.text("speed.start"))
            .on_click(cx.listener(|this, _, window, cx| {
                this.ask_for_approval(Approval::SpeedTest, window, cx);
            }));
        self.speed_row("test", icon!("speed"), true).child(open)
    }

    fn check_row(&self, cx: &mut Context<Self>) -> Div {
        let running = matches!(self.connection, Some(Connection::Checking));
        let name = if running { "speed.checking" } else { "speed.check" };
        let check = button("check_connection", ButtonKind::Plain, None, self.text(name))
            .when(running, |button| button.opacity(0.5))
            .when(!running, |button| {
                button.on_click(cx.listener(|this, _, _, cx| this.check_connection(cx)))
            });
        self.speed_row("causes", icon!("pulse"), false).child(check)
    }

    fn speed_row(&self, name: &str, icon: Svg, first: bool) -> Div {
        list_row(first)
            .child(icon.size(px(20.)).text_color(rgb(highlight_color())))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(title(14.5, self.text(&format!("speed.{name}_title"))))
                    .child(muted(12.5).child(self.text(&format!("speed.{name}_description")))),
            )
    }

    fn check_result(&self, cx: &mut Context<Self>) -> Option<Div> {
        let Some(Connection::Checked(causes)) = &self.connection else {
            return None;
        };
        let count = causes.len();
        let heading = if count == 0 {
            self.text("speed.no_causes")
        } else {
            self.counted_text("speed.causes_found", count)
        };
        Some(
            panel()
                .flex()
                .flex_shrink_0()
                .items_center()
                .justify_between()
                .gap_4()
                .px(px(18.))
                .py(px(12.))
                .child(title(14.5, heading))
                .when(count > 0, |row| row.child(self.details_button(cx))),
        )
    }

    fn details_button(&self, cx: &mut Context<Self>) -> Div {
        if self.streaming() {
            return muted(12.5).child(self.text("privacy.hidden_while_streaming"));
        }
        let shown = self.is_revealed(&Secret::ConnectionDetails);
        let name = if shown { "speed.hide_details" } else { "speed.show_details" };
        let action = button("connection_details", ButtonKind::Plain, None, self.text(name))
            .on_click(cx.listener(move |this, _, window, cx| {
                if shown {
                    this.hide_secrets();
                    cx.notify();
                } else {
                    this.ask_to_reveal(Secret::ConnectionDetails, window, cx);
                }
            }));
        div().flex_shrink_0().child(action)
    }

    fn cause_list(&self) -> Option<Div> {
        let Some(Connection::Checked(causes)) = &self.connection else {
            return None;
        };
        self.is_revealed(&Secret::ConnectionDetails).then(|| {
            let rows = causes.iter().enumerate();
            panel()
                .flex_shrink_0()
                .children(rows.map(|(index, cause)| self.cause_row(*cause, index == 0)))
        })
    }

    fn cause_row(&self, cause: Cause, first: bool) -> Div {
        let name = cause.name();
        let heading = self.text(&format!("cause.{name}.title"));
        let advice = if cause == Cause::Proxy && !Action::Proxy.is_available() {
            "settings_advice"
        } else {
            "advice"
        };
        let heading = heading.replace("{value}", &cause.value());
        list_row(first)
            .child(icon!("warning").size(px(20.)).text_color(rgb(alert_color())))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(title(14.5, heading.into()))
                    .child(muted(12.5).child(self.text(&format!("cause.{name}.{advice}")))),
            )
    }
}
