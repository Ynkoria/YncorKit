use crate::sounds::{Cue, play};
use gpui::*;
use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, SystemTime};
use super::{Dialog, MainWindow, Page, Topic};
use yncorkit_plugins::Plugin;
use yncorkit_plugins::cleanup::{
    Amount, Category, Choice, Contents, Group, Item, Progress, Report, clean,
};

const REFRESH_INTERVAL: Duration = Duration::from_millis(100);
const FORGET_AFTER: Duration = Duration::from_secs(2);

#[derive(Default)]
pub struct Found {
    pub contents: Option<Arc<Contents>>,
    pub amount: Amount,
    pub selected: bool,
    pub picked: BTreeSet<usize>,
}

#[derive(Clone, Copy, Default)]
pub struct Total {
    pub deleted: Amount,
    pub recycled: Amount,
}

pub struct Cleanup {
    pub plugin: Arc<Plugin>,
    pub found: Vec<Found>,
    pub expanded: Option<usize>,
    pub total: Total,
    pub report: Option<Report>,
    pub cleaning: Option<usize>,
    progress: Arc<Progress>,
}

pub struct Cleaning {
    pub plugin: Arc<Plugin>,
    pub report: Report,
    pub time: SystemTime,
}

impl Total {
    pub fn files(&self) -> usize {
        self.deleted.files + self.recycled.files
    }

    pub fn bytes(&self) -> u64 {
        self.deleted.bytes + self.recycled.bytes
    }
}

impl Cleanup {
    fn new(plugin: Arc<Plugin>) -> Self {
        let found = plugin.cleanup.category.iter().map(|category| Found {
            selected: category.is_selected_at_start(),
            ..Found::default()
        });
        Self {
            found: found.collect(),
            plugin,
            expanded: None,
            total: Total::default(),
            report: None,
            cleaning: None,
            progress: Arc::default(),
        }
    }

    pub fn rows(&self, group: Group) -> impl Iterator<Item = (usize, &Category, &Found)> {
        let categories = self.plugin.cleanup.category.iter().zip(&self.found).enumerate();
        categories
            .map(|(index, (category, found))| (index, category, found))
            .filter(move |(_, category, _)| category.group == group)
    }

    pub fn done(&self) -> usize {
        self.progress.done.load(Ordering::Relaxed)
    }

    pub fn is_scanning(&self) -> bool {
        self.found.iter().any(|found| found.contents.is_none())
    }

    pub fn chosen(&self) -> impl Iterator<Item = &Category> {
        let categories = self.plugin.cleanup.category.iter().zip(&self.found);
        categories
            .filter(|(category, found)| {
                if category.group == Group::Large {
                    !found.picked.is_empty()
                } else {
                    found.selected && found.amount.files > 0
                }
            })
            .map(|(category, _)| category)
    }

    fn choices(&self) -> Vec<Choice> {
        let categories = self.plugin.cleanup.category.iter().zip(&self.found);
        categories
            .filter(|(category, _)| !category.place.needs_administrator())
            .filter_map(|(category, found)| {
                let items = match found.contents.as_deref()? {
                    Contents::Bin { size, .. } => {
                        let wanted = found.selected && size.items > 0;
                        return wanted.then_some(Choice::EmptyBin(*size));
                    }
                    Contents::Files(items) => chosen_items(category, found, items),
                };
                let choice = if category.place.goes_to_bin() {
                    Choice::Recycle(items)
                } else {
                    Choice::Delete(items)
                };
                Some(choice)
            })
            .collect()
    }

    fn update_total(&mut self) {
        let mut total = Total::default();
        let choices = self.choices();
        let mut counted = HashSet::new();
        for choice in &choices {
            let (items, amount) = match choice {
                Choice::EmptyBin(size) => {
                    total.deleted.add(size.items, size.bytes);
                    continue;
                }
                Choice::Delete(items) => (items, &mut total.deleted),
                Choice::Recycle(items) => (items, &mut total.recycled),
            };
            for item in items {
                if counted.insert(&item.file.path) {
                    amount.add(1, item.file.size);
                }
            }
        }
        self.total = total;
    }
}

fn chosen_items(category: &Category, found: &Found, items: &[Item]) -> Vec<Item> {
    if category.group == Group::Large {
        let picked = found.picked.iter();
        picked.filter_map(|index| items.get(*index).cloned()).collect()
    } else if found.selected {
        items.to_vec()
    } else {
        Vec::new()
    }
}

impl Drop for Cleanup {
    fn drop(&mut self) {
        self.progress.cancelled.store(true, Ordering::Relaxed);
    }
}

impl MainWindow {
    pub fn open_cleanup(&mut self, cx: &mut Context<Self>) {
        if self.cleanup.is_some() {
            return;
        }
        match self.plugins.first().cloned() {
            Some(plugin) => self.scan_disk(plugin, cx),
            None => self.page = Page::Tools,
        }
    }

    pub fn look_at_cleanup(&mut self, cx: &mut Context<Self>) {
        self.forgetting_cleanup = None;
        if self.cleanup.is_none()
            && let Some(plugin) = self.plugins.first().cloned()
        {
            self.scan_disk(plugin, cx);
        }
    }

    pub fn forget_cleanup_soon(&mut self, cx: &mut Context<Self>) {
        self.forgetting_cleanup = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(FORGET_AFTER).await;
            let _ = this.update(cx, |this, cx| {
                if this.page != Page::Cleanup {
                    this.leave_cleanup();
                    cx.notify();
                }
            });
        }));
    }

    pub fn leave_cleanup(&mut self) {
        if self.cleanup.as_ref().is_some_and(|cleanup| cleanup.cleaning.is_none()) {
            self.cleanup = None;
        }
    }

    pub fn scan_disk(&mut self, plugin: Arc<Plugin>, cx: &mut Context<Self>) {
        let cleanup = Cleanup::new(plugin);
        for (index, category) in cleanup.plugin.cleanup.category.iter().enumerate() {
            let (category, progress) = (category.clone(), cleanup.progress.clone());
            let scan = progress.clone();
            let job = cx.background_spawn(async move {
                let contents = Contents::find(&category, &scan.cancelled);
                let amount = Amount {
                    files: contents.count(),
                    bytes: contents.bytes(),
                };
                (Arc::new(contents), amount)
            });
            cx.spawn(async move |this, cx| {
                let (contents, amount) = job.await;
                let _ = this.update(cx, |this, cx| {
                    if let Some(cleanup) = &mut this.cleanup
                        && Arc::ptr_eq(&cleanup.progress, &progress)
                        && let Some(found) = cleanup.found.get_mut(index)
                    {
                        found.contents = Some(contents);
                        found.amount = amount;
                        cleanup.update_total();
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        self.cleanup = Some(cleanup);
        cx.notify();
    }

    pub fn change_cleanup(
        &mut self,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut Cleanup),
    ) {
        if let Some(cleanup) = &mut self.cleanup
            && cleanup.cleaning.is_none()
        {
            change(cleanup);
            cleanup.update_total();
            cx.notify();
        }
    }

    pub fn forget_picked_files(&mut self) {
        if let Some(cleanup) = &mut self.cleanup
            && cleanup.cleaning.is_none()
        {
            for found in &mut cleanup.found {
                found.picked.clear();
            }
            cleanup.update_total();
        }
    }

    pub fn ask_to_clean(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.refuses_in_safe_mode(cx) {
            self.open_dialog(Dialog::Cleanup, window, cx);
        }
    }

    pub fn stop_cleaning(&mut self) {
        if let Some(cleanup) = &self.cleanup {
            cleanup.progress.cancelled.store(true, Ordering::Relaxed);
        }
    }

    pub fn start_cleaning(&mut self, cx: &mut Context<Self>) {
        if self.is_safe() || !self.cleanup_risk().allows(self.consent) {
            return;
        }
        let Some(cleanup) = &mut self.cleanup else {
            return;
        };
        if cleanup.cleaning.is_some() || cleanup.is_scanning() {
            return;
        }
        let choices = cleanup.choices();
        cleanup.cleaning = Some(cleanup.total.files());
        cleanup.report = None;
        cleanup.expanded = None;
        let progress = cleanup.progress.clone();
        let job = cx.background_spawn(async move { clean(choices, &progress) });
        cx.spawn(async move |this, cx| {
            let report = job.await;
            let _ = this.update(cx, |this, cx| this.finish_cleaning(report, cx));
        })
        .detach();
        self.refresh_while_cleaning(cx);
    }

    fn refresh_while_cleaning(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(REFRESH_INTERVAL).await;
                let running = this.update(cx, |this, cx| {
                    cx.notify();
                    this.cleanup.as_ref().is_some_and(|cleanup| cleanup.cleaning.is_some())
                });
                if !running.unwrap_or(false) {
                    return;
                }
            }
        })
        .detach();
    }

    fn finish_cleaning(&mut self, report: Report, cx: &mut Context<Self>) {
        let Some(cleanup) = self.cleanup.take() else {
            return;
        };
        let plugin = cleanup.plugin.clone();
        let name = self.plugin_text(&plugin, "title");
        let result = self.report_lines(&report).into_iter().next();
        self.notifications.add(Topic::Cleanup, name, result);
        play(Cue::Done);
        self.cleanings.push(Cleaning {
            plugin: plugin.clone(),
            report: report.clone(),
            time: SystemTime::now(),
        });
        if self.page == Page::Cleanup {
            self.scan_disk(plugin, cx);
            if let Some(cleanup) = &mut self.cleanup {
                cleanup.report = Some(report);
            }
        }
        cx.notify();
    }
}
