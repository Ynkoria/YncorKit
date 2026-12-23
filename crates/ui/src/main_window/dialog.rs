use crate::style::*;
use crate::wheel::Tool;
use gpui::prelude::*;
use gpui::*;
use std::sync::Arc;
use super::{MainWindow, Secret};
use yncorkit_actions::Action;
use yncorkit_plugins::Plugin;

const SPEED_TEST_PAGE: &str = "https://speed.cloudflare.com";

#[derive(Clone, PartialEq)]
pub enum Approval {
    Reveal(Secret),
    SpeedTest,
}

impl Approval {
    fn texts(&self) -> [&'static str; 3] {
        match self {
            Self::Reveal(Secret::Record(_)) => {
                ["privacy.title", "privacy.record_warning", "privacy.show"]
            }
            Self::Reveal(Secret::ConnectionDetails) => {
                ["privacy.title", "privacy.connection_warning", "privacy.show"]
            }
            Self::SpeedTest => ["speed.title", "speed.warning", "speed.open"],
        }
    }
}

#[derive(Clone, PartialEq)]
pub enum Dialog {
    Approval {
        approval: Approval,
        confirmed: bool,
    },
    Action(Action),
    Cleanup,
    ToolOptions(Tool),
    CustomColor,
    Plugin {
        plugin: Arc<Plugin>,
        content: Arc<Vec<u8>>,
    },
}

impl MainWindow {
    pub fn open_dialog(&mut self, dialog: Dialog, window: &mut Window, cx: &mut Context<Self>) {
        self.dialog = Some(dialog);
        self.dialog_focus.focus(window, cx);
        cx.notify();
    }

    pub fn ask_for_approval(
        &mut self,
        approval: Approval,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let dialog = Dialog::Approval {
            approval,
            confirmed: false,
        };
        self.open_dialog(dialog, window, cx);
    }

    pub fn close_dialog(&mut self, cx: &mut Context<Self>) {
        self.dialog = None;
        cx.notify();
    }

    pub fn keep_focus_in_dialog(&self, forward: bool, window: &mut Window, cx: &mut App) {
        const MAX_CONTROLS: usize = 500;
        for _ in 0..MAX_CONTROLS {
            if forward {
                window.focus_next(cx);
            } else {
                window.focus_prev(cx);
            }
            if self.dialog.is_none() || self.dialog_focus.contains_focused(window, cx) {
                return;
            }
        }
    }

    pub fn dialog_layer(&self, cx: &mut Context<Self>) -> Option<Div> {
        let dialog = self.dialog.as_ref()?;
        let (heading, body, buttons) = match dialog {
            Dialog::Approval { approval, confirmed } => {
                let [heading, warning, action] = approval.texts().map(|name| self.text(name));
                (
                    heading,
                    self.approval_body(warning, *confirmed, cx),
                    div().child(self.approval_button(action, *confirmed, cx)),
                )
            }
            Dialog::Action(action) => (
                self.text(&format!("tool.{}.title", action.name())),
                dialog_text(self.text(&format!("tool.{}.effect", action.name()))),
                div().child(self.action_button(*action, cx)),
            ),
            Dialog::Cleanup => (
                self.text("cleanup.confirm_title"),
                dialog_text(self.cleanup_effects()),
                div().child(self.cleanup_button(cx)),
            ),
            Dialog::ToolOptions(tool) => (
                self.tool_heading(*tool),
                self.all_tool_options(*tool, cx),
                div().child(
                    button("done", ButtonKind::Primary, None, self.text("button.done"))
                        .on_click(cx.listener(|this, _, _, cx| this.close_dialog(cx))),
                ),
            ),
            Dialog::CustomColor => (
                self.text("theme.add_color"),
                self.custom_color(),
                self.custom_color_buttons(cx),
            ),
            Dialog::Plugin { plugin, content } => (
                self.text("plugins.confirm_title"),
                dialog_text(self.plugin_summary(plugin)),
                div().child(self.install_button(content.clone(), cx)),
            ),
        };
        let is_question = !matches!(dialog, Dialog::ToolOptions(_));
        let cancel = button("cancel", ButtonKind::Plain, None, self.text("button.cancel"))
            .on_click(cx.listener(|this, _, _, cx| this.close_dialog(cx)));
        let cancel = is_question.then_some(cancel);
        let card = div()
            .id("dialog")
            .role(Role::Dialog)
            .aria_label(heading.clone())
            .track_focus(&self.dialog_focus)
            .flex()
            .flex_col()
            .gap(px(14.))
            .w(px(450.))
            .p(px(22.))
            .rounded(corner_size(12.))
            .border_1()
            .border_color(line_color())
            .bg(rgb(surface_color()))
            .child(title(18., heading))
            .child(body)
            .child(div().flex().justify_end().gap_2().children(cancel).child(buttons));
        let layer = div().absolute().inset_0().occlude();
        Some(
            layer
                .flex()
                .items_center()
                .justify_center()
                .bg(faded(tone(0x141417), 0xb0))
                .child(card),
        )
    }

    fn approval_body(
        &self,
        warning: SharedString,
        confirmed: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let label = self.text("privacy.confirm");
        dialog_text(warning).child(
            checkbox("confirm", confirmed, label)
                .on_click(cx.listener(|this, _, _, cx| this.toggle_confirmation(cx))),
        )
    }

    fn toggle_confirmation(&mut self, cx: &mut Context<Self>) {
        if let Some(Dialog::Approval { confirmed, .. }) = &mut self.dialog {
            *confirmed = !*confirmed;
            cx.notify();
        }
    }

    fn approval_button(
        &self,
        action: SharedString,
        confirmed: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let show = button("approve", ButtonKind::Accent, None, action);
        if !confirmed {
            return show.opacity(0.4).tab_stop(false);
        }
        show.on_click(cx.listener(|this, _, _, cx| {
            if let Some(Dialog::Approval { approval, confirmed: true }) = this.dialog.take() {
                match approval {
                    Approval::Reveal(secret) => this.reveal(secret, cx),
                    Approval::SpeedTest => cx.open_url(SPEED_TEST_PAGE),
                }
                cx.notify();
            }
        }))
    }

    fn action_button(&self, action: Action, cx: &mut Context<Self>) -> Stateful<Div> {
        button("run", ButtonKind::Accent, None, self.text("button.continue")).on_click(
            cx.listener(move |this, _, _, cx| {
                this.close_dialog(cx);
                this.run_action(action, false, cx);
            }),
        )
    }
}

fn dialog_text(text: SharedString) -> Div {
    let paragraphs: Vec<_> = text
        .lines()
        .map(|line| div().child(SharedString::from(line.to_owned())))
        .collect();
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .text_size(font_size(13.5))
        .children(paragraphs)
}
