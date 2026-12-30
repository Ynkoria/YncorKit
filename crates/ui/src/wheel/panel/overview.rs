use crate::language::format_time;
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
    pub fn speed_cards(&self, panel: &Panel, cx: &mut Context<Self>) -> Vec<Div> {
        let accent = self.light();
        let main = panel.main.read(cx);
        let [test, description, start] =
            ["speed.test_title", "speed.test_description", "speed.start"].map(|name| main.text(name));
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
        let actions = rows::card()
            .pt(px(12.))
            .pb(px(5.))
            .child(rows::row(icon!("speed"), accent, test, description).child(start))
            .child(self.check_row(panel, cx));
        vec![self.network_card(panel, cx), actions]
    }

    pub fn check_row(&self, panel: &Panel, cx: &mut Context<Self>) -> Div {
        let main = panel.main.read(cx);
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
        let [causes, check, details] =
            ["speed.causes_title", "speed.check", "button.details"].map(|name| main.text(name));
        let check = button("panel_check", ButtonKind::Plain, None, check)
            .when(running, |button| button.opacity(0.5))
            .when(!running, |button| {
                button.on_click(cx.listener(|this, _, _, cx| {
                    this.with_main(cx, MainWindow::check_connection);
                }))
            });
        let details = found.then(|| self.open_page("panel_details", details, Page::Speed, cx));
        rows::row(icon!("pulse"), self.light(), causes, state).children(details).child(check)
    }

    pub fn history_card(&self, panel: &Panel, cx: &mut Context<Self>) -> Div {
        let accent = self.light();
        let main = panel.main.read(cx);
        let jobs = main.jobs.list.iter().map(|job| {
            let name = main.text(&format!("tool.{}.title", job.action.name()));
            (job.time, action_icon(job.action), name, main.job_text(job), job.is_done())
        });
        let cleanings = main.cleanings.iter().map(|cleaning| {
            let result = main.report_lines(&cleaning.report).into_iter().next().unwrap_or_default();
            (cleaning.time, icon!("clean"), main.plugin_text(&cleaning.plugin, "title"), result, true)
        });
        let mut done: Vec<_> = jobs.chain(cleanings).collect();
        done.sort_by_key(|(time, ..)| std::cmp::Reverse(*time));
        let empty = done.is_empty().then(|| rows::note(main.text("history.empty")));
        let list = done.into_iter().take(MAX_JOBS).map(|(time, icon, name, result, is_good)| {
            let (mark, color) = if is_good {
                (icon!("check"), good_color())
            } else {
                (icon!("alert"), caution_color())
            };
            rows::row(icon, accent, name, result)
                .child(rows::faint(12.).flex_shrink_0().child(format_time(&main.translation, time)))
                .child(mark.flex_shrink_0().size(px(16.)).text_color(rgb(color)))
        });
        let list: Vec<_> = list.collect();
        let heading = rows::heading(main.text("menu.history"), Some(main.text("history.not_saved")));
        let label = main.text("tools.open");
        let open = self.open_page("panel_history", label, Page::History, cx);
        rows::card().child(heading.child(open)).children(list).children(empty)
    }

    pub fn open_page(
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
