use crate::safety::Crash;
use crate::style::*;
use crate::wheel::Tool;
use gpui::prelude::*;
use gpui::*;
use std::path::PathBuf;
use std::sync::Arc;
use super::{MainWindow, Rescue, Secret};
use yncorkit_actions::Action;
use yncorkit_mods::Saved;
use yncorkit_notebook::Note;
use yncorkit_plugins::Plugin;
use yncorkit_risk::{Assessment, Level};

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
    Rescue(Rescue),
    Report {
        crash: Crash,
        returns: bool,
    },
    Note(Option<(String, Note)>),
    ModStart(Saved),
    ModRun {
        saved: Saved,
        files: Vec<PathBuf>,
    },
    Plugin {
        plugin: Arc<Plugin>,
        content: Arc<Vec<u8>>,
    },
}

impl MainWindow {
    pub fn open_dialog(&mut self, dialog: Dialog, window: &mut Window, cx: &mut Context<Self>) {
        self.dialog = Some(dialog);
        self.consent = false;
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
        self.consent = false;
        self.show_waiting_mod(cx);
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

    pub fn dialog_layer(&self, cx: &mut Context<Self>) -> Option<Arriving<Div>> {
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
            Dialog::Action(action) => {
                let risk = self.action_risk(*action);
                let heading = self.text(&format!("tool.{}.title", action.name()));
                let effects = dialog_text(self.text(&format!("tool.{}.effect", action.name())));
                let run = self.action_button(*action, &risk, cx);
                if risk.level >= Level::High {
                    return Some(self.dimmed(self.risk_window(&risk, heading, effects, run, cx)));
                }
                (heading, effects.child(self.risk_details(&risk)), div().child(run))
            }
            Dialog::Cleanup => {
                let risk = self.cleanup_risk();
                let heading = self.text("cleanup.confirm_title");
                let effects = dialog_text(self.cleanup_effects());
                let run = self.cleanup_button(&risk, cx);
                if risk.level >= Level::High {
                    return Some(self.dimmed(self.risk_window(&risk, heading, effects, run, cx)));
                }
                (heading, effects.child(self.risk_details(&risk)), div().child(run))
            }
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
            Dialog::Rescue(rescue) => self.rescue_dialog(rescue, cx),
            Dialog::Report { crash, returns } => self.report_dialog(crash, *returns, cx),
            Dialog::Note(note) => {
                let name = if note.is_some() { "saved.edit_note" } else { "saved.new_notes" };
                let hint = muted(12.5).child(self.text("wheel.quick_note_hint"));
                let save = button("save_note", ButtonKind::Primary, None, self.text("wheel.save"))
                    .on_click(cx.listener(|this, _, _, cx| this.save_note(cx)));
                (
                    self.text(name),
                    div().flex().flex_col().gap(px(10.)).child(self.note_box.clone()).child(hint),
                    div().child(save),
                )
            }
            Dialog::ModStart(saved) => {
                let risk = saved.content.assessment();
                let is_high = risk.level >= Level::High;
                let text = if is_high { "mods.start_high" } else { "mods.start_text" };
                let started = saved.clone();
                let start = button("start_mod", ButtonKind::Accent, None, self.text("mods.turn_on"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.set_mod_active(&started, true, cx);
                        this.close_dialog(cx);
                    }));
                (
                    saved.content.name.clone().into(),
                    dialog_text(self.text(text)).child(self.risk_details(&risk)),
                    div().child(start),
                )
            }
            Dialog::ModRun { saved, files } => {
                let risk = saved.content.assessment();
                let text = self.counted_text("mods.run_text", files.len());
                let (started, files) = (saved.clone(), files.clone());
                let run = self.text("button.continue");
                let run = self.risky_button("run", run, &risk, cx, move |this, cx| {
                    this.run_mod(&started, files.clone(), cx);
                });
                let name = saved.content.name.clone().into();
                let window = self.risk_window(&risk, name, dialog_text(text), run, cx);
                return Some(self.dimmed(window));
            }
            Dialog::Plugin { plugin, content } => (
                self.text("plugins.confirm_title"),
                dialog_text(self.plugin_summary(plugin)),
                div().child(self.install_button(content.clone(), cx)),
            ),
        };
        let is_question =
            !matches!(dialog, Dialog::ToolOptions(_) | Dialog::Rescue(_) | Dialog::Report { .. });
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
        Some(self.dimmed(card))
    }

    fn dimmed(&self, card: Stateful<Div>) -> Arriving<Div> {
        let back = div()
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .bg(faded(tone(0x141417), 0xb0))
            .child(arrive("dialog_card", [0., 14.], card));
        arrive("dialog_back", [0., 0.], back)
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

    fn action_button(
        &self,
        action: Action,
        risk: &Assessment,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.risky_button("run", self.text("button.continue"), risk, cx, move |this, cx| {
            this.run_action(action, false, cx);
        })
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
