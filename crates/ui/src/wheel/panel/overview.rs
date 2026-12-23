use crate::main_window::{Approval, Connection, MainWindow, Page};
use crate::pages::action_icon;
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::super::WheelWindow;
use super::super::control::leave_for;
use super::{Panel, rows};

const MAX_JOBS: usize = 6;

impl WheelWindow {
    pub fn speed_card(&self, panel: &Panel, cx: &mut Context<Self>) -> Div {
        let accent = self.light();
        let main = panel.main.read(cx);
        let heading = rows::heading(main.text("speed.title"), None);
        let (state, running, found) = match &main.connection {
            None => (main.text("speed.causes_description"), false, false),
            Some(Connection::Checking) => (main.text("speed.checking"), true, false),
            Some(Connection::Checked(causes)) if causes.is_empty() => {
                (main.text("speed.no_causes"), false, false)
            }
            Some(Connection::Checked(causes)) => {
                (main.counted_text("speed.causes_found", causes.len()), false, true)
            }
        };
        let test = [main.text("speed.test_title"), main.text("speed.test_description")];
        let causes = main.text("speed.causes_title");
        let [start, check, details] =
            ["speed.start", "speed.check", "button.details"].map(|name| main.text(name));
        let start = button("panel_test", ButtonKind::Accent, None, start).on_click(cx.listener(
            |_, _, _, cx| {
                leave_for(
                    Box::new(|main, window, cx| {
                        main.go_to(Page::Speed, cx);
                        main.ask_for_approval(Approval::SpeedTest, window, cx);
                    }),
                    cx,
                );
            },
        ));
        let check = button("panel_check", ButtonKind::Plain, None, check)
            .when(running, |button| button.opacity(0.5))
            .when(!running, |button| {
                button.on_click(cx.listener(|this, _, _, cx| {
                    this.with_main(cx, MainWindow::check_connection);
                }))
            });
        let details = found.then(|| self.open_page("panel_details", details, Page::Speed, cx));
        let [test, test_description] = test;
        rows::card()
            .child(heading)
            .child(rows::row(icon!("speed"), accent, test, test_description).child(start))
            .child(
                rows::row(icon!("pulse"), accent, causes, state).children(details).child(check),
            )
    }

    pub fn cleanup_card(&self, panel: &Panel, cx: &mut Context<Self>) -> Div {
        let main = panel.main.read(cx);
        let heading = rows::heading(main.text("wheel.tool.cleanup"), None);
        let texts = ["title", "description"].map(|area| {
            main.text(&format!("shortcut.cleaning.{area}"))
        });
        let label = main.text("tools.open");
        let open = self.open_page("panel_cleanup", label, Page::Cleanup, cx);
        let [text, description] = texts;
        rows::card()
            .child(heading)
            .child(rows::row(icon!("clean"), self.light(), text, description).child(open))
    }

    pub fn history_card(&self, panel: &Panel, cx: &mut Context<Self>) -> Div {
        let accent = self.light();
        let main = panel.main.read(cx);
        let jobs = main.jobs.list.iter().rev().take(MAX_JOBS).map(|job| {
            let text = main.text(&format!("tool.{}.title", job.action.name()));
            rows::row(action_icon(job.action), accent, text, main.job_text(job))
        });
        let jobs: Vec<_> = jobs.collect();
        let empty = jobs.is_empty().then(|| rows::note(main.text("history.empty")));
        let heading = rows::heading(main.text("menu.history"), None);
        let label = main.text("tools.open");
        let open = self.open_page("panel_history", label, Page::History, cx);
        rows::card().child(heading.child(open)).children(jobs).children(empty)
    }

    pub fn settings_card(&self, panel: &Panel, cx: &mut Context<Self>) -> Div {
        let accent = self.light();
        let main = panel.main.read(cx);
        let heading = rows::heading(main.text("menu.settings"), None);
        let streaming = main.streaming();
        let state = main.text(if streaming { "settings.on" } else { "settings.off" });
        let texts = ["settings.streaming", "settings.streaming_description"];
        let [text, description] = texts.map(|name| main.text(name));
        let all = main.text("wheel.all_settings");
        let switch = button("panel_streaming", ButtonKind::Plain, None, state)
            .when(streaming, |button| button.border_color(rgb(accent)))
            .on_click(cx.listener(|this, _, _, cx| {
                this.with_main(cx, MainWindow::toggle_streaming);
            }));
        let open = self.open_page("panel_settings", all, Page::Settings, cx);
        rows::card()
            .child(heading.child(open))
            .child(rows::row(icon!("eye-off"), accent, text, description).child(switch))
    }

    fn open_page(
        &self,
        id: &'static str,
        text: SharedString,
        page: Page,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        button(id, ButtonKind::Plain, None, text).on_click(cx.listener(move |_, _, _, cx| {
            leave_for(Box::new(move |main, _, cx| main.go_to(page, cx)), cx);
        }))
    }
}
