mod card;
mod filters;
mod shortcuts;

use crate::language::format_size;
use crate::main_window::{Job, JobState, MainWindow, Page, ToolOrder};
use crate::module::Module;
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use yncorkit_actions::{Action, Outcome};

const NARROW: f32 = 1280.;

pub fn action_icon(action: Action) -> Svg {
    match action {
        Action::DnsCache => icon!("globe"),
        Action::Proxy => icon!("route"),
        Action::Explorer => icon!("window"),
        Action::Display => icon!("display"),
        Action::StoreCache => icon!("store"),
        Action::StoreDownloads => icon!("download"),
        Action::NameLookup => icon!("globe"),
        Action::PrintQueue | Action::StartServices(_) => icon!("solve"),
    }
}

pub fn columns(window: &Window) -> usize {
    if window.viewport_size().width < px(NARROW) { 2 } else { 3 }
}

impl MainWindow {
    pub fn tools_page(
        &self,
        area: Stateful<Div>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let shown = self.shown_modules(cx);
        let cards: Vec<_> = shown.iter().map(|module| self.module_card(*module, cx)).collect();
        let grid = div().grid().grid_cols(columns(window) as u16).flex_shrink_0().gap(px(14.));
        area.child(self.tools_heading(cx))
            .child(self.tool_filters(cx))
            .when(cards.is_empty(), |area| area.child(self.no_results()))
            .child(grid.children(cards))
    }

    fn shown_modules(&self, cx: &App) -> Vec<Module> {
        let toolbox = &self.toolbox;
        let mut shown: Vec<_> = Module::available()
            .filter(|module| toolbox.category.is_none_or(|category| module.category() == category))
            .filter(|module| toolbox.shows_on.is_none_or(|wanted| self.is_on(*module) == wanted))
            .filter(|module| {
                let category = self.text(&format!("tools.{}", module.category().name()));
                let [heading, description] = self.module_texts(*module);
                self.matches_search(&[heading, description, category], cx)
            })
            .collect();
        match toolbox.order {
            ToolOrder::Usual => {}
            ToolOrder::Name => {
                shown.sort_by_cached_key(|module| self.module_texts(*module)[0].to_lowercase());
            }
            ToolOrder::OnFirst => shown.sort_by_key(|module| !self.is_on(*module)),
        }
        shown
    }

    fn tools_heading(&self, cx: &mut Context<Self>) -> Div {
        let is_whole = Module::available().all(|module| module == Module::Taskbar || self.is_on(module));
        let all = button("turn_on_all", ButtonKind::Primary, Some(icon!("check")), self.text("module.turn_on_all"))
            .when(is_whole, |button| button.opacity(0.45).tab_stop(false))
            .when(!is_whole, |button| {
                button.on_click(cx.listener(|this, _, _, cx| this.turn_on_all(cx)))
            });
        let is_reading = self.toolbox.is_reading() || self.startup.is_reading();
        let again = button("refresh", ButtonKind::Plain, Some(icon!("refresh")), self.text("startup.again"))
            .when(is_reading, |button| button.opacity(0.5))
            .when(!is_reading, |button| {
                button.on_click(cx.listener(|this, _, _, cx| this.refresh_tools(cx)))
            });
        page_heading(
            self.text("menu.tools"),
            self.text("module.description"),
            div().child(all).child(again),
        )
    }

    pub fn tools_footer(&self) -> Option<Div> {
        if self.page != Page::Tools {
            return None;
        }
        let total = Module::available().count();
        let on = Module::available().filter(|module| self.is_on(*module)).count();
        let counted = |name: &str, count, color: u32| {
            let dot = div().size(px(6.)).rounded_full().bg(rgb(color));
            let text = self.counted_text(&format!("module.{name}"), count);
            div().flex().items_center().gap(px(7.)).child(dot).child(text)
        };
        let memory = self.toolbox.memory.map(|memory| {
            let size = format_size(&self.translation, memory);
            self.text("module.memory").replace("{size}", &size)
        });
        Some(
            muted(12.5)
                .flex()
                .flex_shrink_0()
                .items_center()
                .gap(px(20.))
                .px(px(28.))
                .py(px(10.))
                .border_t_1()
                .border_color(line_color())
                .child(counted("total", total, highlight_color()))
                .child(counted("on_count", on, good_color()))
                .child(counted("off_count", total - on, muted_color()))
                .child(div().flex_1())
                .children(memory.map(|text| {
                    let icon = icon!("memory").size(px(15.)).text_color(rgb(muted_color()));
                    div().flex().items_center().gap(px(7.)).child(icon).child(text)
                })),
        )
    }

    pub fn undo_button(&self, action: Action, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let available = self.jobs.can_undo(action) && !self.jobs.is_running(action);
        available.then(|| {
            button("undo", ButtonKind::Plain, None, self.text("tools.undo"))
                .on_click(cx.listener(move |this, _, _, cx| this.run_action(action, true, cx)))
        })
    }

    pub fn job_text(&self, job: &Job) -> SharedString {
        match job.state {
            JobState::Running => self.text("tools.running"),
            JobState::Failed => self.text("tools.failed"),
            JobState::Finished(_) if job.undo => self.text("tools.undone"),
            JobState::Finished(Outcome::Done) => {
                self.text(&format!("tool.{}.done", job.action.name()))
            }
            JobState::Finished(Outcome::NothingToDo) if job.action.is_repair() => {
                self.text("tools.already_solved")
            }
            JobState::Finished(Outcome::NothingToDo) => self.text("tools.nothing_to_do"),
            JobState::Finished(Outcome::NotInstalled) => self.text("tools.not_installed"),
            JobState::Finished(Outcome::NotSolved) => self.text("tools.not_solved"),
            JobState::Finished(Outcome::Declined) => self.text("tools.declined"),
        }
    }
}
