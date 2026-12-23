use gpui::*;
use std::time::SystemTime;
use super::{Dialog, MainWindow, Notice};
use yncorkit_actions::{ALL_ACTIONS, Action, Outcome};

#[derive(Clone, Copy, PartialEq)]
pub enum JobState {
    Running,
    Finished(Outcome),
    Failed,
}

pub struct Job {
    pub action: Action,
    pub undo: bool,
    pub state: JobState,
    pub time: SystemTime,
    _task: Task<()>,
}

impl Job {
    pub fn is_done(&self) -> bool {
        let is_open = matches!(self.state, JobState::Finished(Outcome::NotSolved | Outcome::Declined));
        self.state != JobState::Failed && !is_open
    }
}

#[derive(Default)]
pub struct Jobs {
    pub list: Vec<Job>,
    undoable: Vec<Action>,
}

impl Jobs {
    pub fn load() -> Self {
        Self {
            list: Vec::new(),
            undoable: undoable(),
        }
    }

    pub fn latest(&self, action: Action) -> Option<&Job> {
        self.list.iter().rev().find(|job| job.action == action)
    }

    pub fn is_running(&self, action: Action) -> bool {
        self.latest(action)
            .is_some_and(|job| job.state == JobState::Running)
    }

    pub fn can_undo(&self, action: Action) -> bool {
        self.undoable.contains(&action)
    }
}

fn undoable() -> Vec<Action> {
    ALL_ACTIONS
        .into_iter()
        .filter(|action| action.can_undo())
        .collect()
}

impl MainWindow {
    pub fn choose_action(&mut self, action: Action, window: &mut Window, cx: &mut Context<Self>) {
        if !action.needs_approval() {
            self.run_action(action, false, cx);
            return;
        }
        self.open_dialog(Dialog::Action(action), window, cx);
    }

    fn finish_repair(&mut self, action: Action, cx: &mut Context<Self>) {
        let Some(job) = self.jobs.latest(action) else {
            return;
        };
        let is_problem = !job.is_done();
        self.notice = Some(Notice { text: self.job_text(job), is_problem });
        self.start_scan(cx);
    }

    pub fn run_action(&mut self, action: Action, undo: bool, cx: &mut Context<Self>) {
        if self.jobs.is_running(action) {
            return;
        }
        let index = self.jobs.list.len();
        let job = cx.background_spawn(async move {
            let result = if undo { action.undo() } else { action.run() };
            (result, undoable())
        });
        let task = cx.spawn(async move |this, cx| {
            let (result, undoable) = job.await;
            let _ = this.update(cx, |this, cx| {
                this.jobs.undoable = undoable;
                if let Some(job) = this.jobs.list.get_mut(index) {
                    job.state = result.map_or(JobState::Failed, JobState::Finished);
                    job.time = SystemTime::now();
                }
                if action.is_repair() {
                    this.finish_repair(action, cx);
                }
                cx.notify();
            });
        });
        self.jobs.list.push(Job {
            action,
            undo,
            state: JobState::Running,
            time: SystemTime::now(),
            _task: task,
        });
        cx.notify();
    }
}
