use crate::pages::action_icon;
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::super::WheelWindow;
use super::super::control::leave_for;
use super::{Panel, rows};
use yncorkit_actions::Action;

pub const INTERNET: [Action; 2] = [Action::DnsCache, Action::Proxy];

impl WheelWindow {
    pub fn action_card(
        &self,
        panel: &Panel,
        actions: &[Action],
        cx: &mut Context<Self>,
    ) -> Div {
        let accent = self.light();
        let main = panel.main.read(cx);
        let heading = rows::heading(main.text(&format!("wheel.tool.{}", panel.tool.name())), None)
            .min_h(px(46.));
        let texts: Vec<_> = actions
            .iter()
            .filter(|action| action.is_available() && main.allows(**action))
            .map(|action| {
                let name = action.name();
                let running = main.jobs.is_running(*action);
                let state = main.jobs.latest(*action).map(|job| main.job_text(job));
                let description = main.text(&format!("tool.{name}.description"));
                let button = if running {
                    "tools.running"
                } else if panel.asked == Some(*action) {
                    "wheel.confirm"
                } else {
                    "wheel.apply"
                };
                (
                    *action,
                    running,
                    main.text(&format!("tool.{name}.title")),
                    state.unwrap_or(description),
                    main.text(button),
                )
            })
            .collect();
        let list = texts.into_iter().map(|(action, running, text, description, label)| {
            let asked = panel.asked == Some(action);
            let kind = if asked { ButtonKind::Accent } else { ButtonKind::Plain };
            let apply = button(action.name(), kind, None, label)
                .when(running, |button| button.opacity(0.5))
                .when(!running, |button| {
                    button.on_click(cx.listener(move |this, _, _, cx| this.apply(action, cx)))
                });
            rows::row(action_icon(action), accent, text, description).child(apply)
        });
        rows::card().child(heading).children(list)
    }

    fn apply(&mut self, action: Action, cx: &mut Context<Self>) {
        if action.needs_approval() {
            leave_for(
                Box::new(move |main, window, cx| main.choose_action(action, window, cx)),
                cx,
            );
            return;
        }
        let Some(panel) = &mut self.panel else {
            return;
        };
        if panel.asked == Some(action) {
            panel.asked = None;
            self.with_main(cx, |main, cx| main.run_action(action, false, cx));
        } else {
            panel.asked = Some(action);
        }
        cx.notify();
    }
}
