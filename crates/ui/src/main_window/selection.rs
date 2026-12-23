use gpui::*;
use super::{MainWindow, Page};
use yncorkit_scan::{Finding, Private, RecordAddress, record_description};

pub type RecordKey = (String, Private);

pub struct Expanded {
    pub key: RecordKey,
    pub windows_message: Option<SharedString>,
    record: Option<RecordAddress>,
    _task: Option<Task<()>>,
}

pub fn key(finding: &Finding) -> RecordKey {
    (finding.name.clone(), finding.subject.clone())
}

impl MainWindow {
    pub fn toggle_details(&mut self, finding: &Finding, cx: &mut Context<Self>) {
        let key = key(finding);
        let close = self.expanded.as_ref().is_some_and(|expanded| expanded.key == key);
        self.hide_secrets();
        self.expanded = (!close).then(|| Expanded {
            key,
            windows_message: None,
            record: finding.record.clone(),
            _task: None,
        });
        cx.notify();
    }

    pub fn show_finding(&mut self, finding: &Finding, cx: &mut Context<Self>) {
        self.go_to(Page::Warnings, cx);
        self.expanded = None;
        self.toggle_details(finding, cx);
    }

    pub fn read_windows_message(&mut self, cx: &mut Context<Self>) {
        let Some(expanded) = &mut self.expanded else {
            return;
        };
        let Some(record) = expanded.record.clone() else {
            return;
        };
        let job = cx.background_spawn(async move { record_description(record.channel, record.record_id) });
        expanded._task = Some(cx.spawn(async move |this, cx| {
            let content = job.await.ok().flatten();
            let _ = this.update(cx, |this, cx| {
                if this.revealed.is_some()
                    && let Some(expanded) = &mut this.expanded
                {
                    expanded.windows_message = content.map(SharedString::from);
                    cx.notify();
                }
            });
        }));
    }
}
