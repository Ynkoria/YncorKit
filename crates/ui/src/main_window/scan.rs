use gpui::*;
use std::time::SystemTime;
use super::MainWindow;
use yncorkit_actions::Action;
use yncorkit_scan::{ALL_CHECKS, Check, Finding, Status, sort_findings};

#[derive(Default)]
pub struct Scan {
    pub findings: Vec<Finding>,
    pub failed: Vec<Check>,
    pub finished_at: Option<SystemTime>,
    pending: usize,
    _tasks: Vec<Task<()>>,
}

impl Scan {
    pub fn is_running(&self) -> bool {
        self.pending > 0
    }

    pub fn problems(&self) -> impl Iterator<Item = &Finding> {
        self.findings
            .iter()
            .filter(|finding| matches!(finding.status, Status::Fixable | Status::Manual))
    }

    pub fn with_status(&self, status: Status) -> impl Iterator<Item = &Finding> {
        self.findings.iter().filter(move |finding| finding.status == status)
    }

    fn add_result(&mut self, check: Check, result: Option<Vec<Finding>>) {
        match result {
            Some(findings) => self.findings.extend(findings.into_iter().map(with_honest_status)),
            None => self.failed.push(check),
        }
        sort_findings(&mut self.findings);
        self.pending -= 1;
        if self.pending == 0 {
            self.finished_at = Some(SystemTime::now());
        }
    }
}

fn with_honest_status(mut finding: Finding) -> Finding {
    if finding.status == Status::Fixable && Action::repair_of(&finding.name).is_none() {
        finding.status = Status::Manual;
    }
    finding
}

impl MainWindow {
    pub fn start_scan(&mut self, cx: &mut Context<Self>) {
        self.hide_secrets();
        self.expanded = None;
        self.scan = Scan {
            pending: ALL_CHECKS.len(),
            _tasks: ALL_CHECKS.map(|check| self.run_check(check, cx)).into(),
            ..Scan::default()
        };
        cx.notify();
    }

    fn run_check(&self, check: Check, cx: &mut Context<Self>) -> Task<()> {
        let period = self.settings.period;
        let job = cx.background_spawn(async move { check.run(period).ok() });
        let job = job.with_timeout(period.time_limit(), cx.background_executor());
        cx.spawn(async move |this, cx| {
            let result = job.await.ok().flatten();
            let _ = this.update(cx, |this, cx| {
                this.scan.add_result(check, result);
                if !this.scan.is_running() {
                    this.scan_finished();
                }
                cx.notify();
            });
        })
    }
}
