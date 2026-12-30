use gpui::*;
use std::collections::{HashMap, VecDeque};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use super::editor::drawable;
use super::{MainWindow, Page};
use yncorkit_notebook::{Screenshot, remove_screenshot, screenshots, thumbnail};
use yncorkit_platform::journal;
use yncorkit_platform::screen::Capture;
use yncorkit_video::Picture;

pub const MAX_SHOWN: usize = 60;
const THUMBNAIL: (u32, u32) = (440, 260);
const AT_ONCE: usize = 4;

#[derive(Default)]
pub struct Gallery {
    pub screenshots: Option<Vec<Screenshot>>,
    pub thumbnails: HashMap<PathBuf, Arc<RenderImage>>,
    pub message: Option<&'static str>,
    pub is_unreadable: bool,
    loading: Option<Task<()>>,
}

impl Gallery {
    fn show(&mut self, found: io::Result<Vec<Screenshot>>, wanted: usize) -> Vec<PathBuf> {
        self.is_unreadable = found.is_err();
        let found = self.screenshots.insert(found.unwrap_or_default());
        let shown = found.iter().take(wanted).map(|shot| shot.path.clone());
        shown.filter(|path| !self.thumbnails.contains_key(path)).collect()
    }
}

impl MainWindow {
    pub fn refresh_gallery(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.page, Page::Screenshots | Page::Saved) || self.streaming() {
            for image in std::mem::take(&mut self.gallery).thumbnails.into_values() {
                cx.drop_image(image, None);
            }
            return;
        }
        let job = cx.background_spawn(async { screenshots() });
        self.gallery.loading = Some(cx.spawn(async move |this, cx| {
            let found = job.await;
            let Ok(missing) = this.update(cx, |this, cx| {
                cx.notify();
                let wanted = this.pictures_wanted();
                this.gallery.show(found, wanted)
            }) else {
                return;
            };
            let background = cx.background_executor().clone();
            let mut jobs = missing.into_iter().map(|path| {
                let source = path.clone();
                (path, background.spawn(async move { small_picture(&source) }))
            });
            let mut started: VecDeque<_> = jobs.by_ref().take(AT_ONCE).collect();
            while let Some((path, job)) = started.pop_front() {
                let image = job.await;
                started.extend(jobs.next());
                let updated = this.update(cx, |this, cx| {
                    if let Some(image) = image {
                        this.gallery.thumbnails.insert(path, image);
                        cx.notify();
                    }
                });
                if updated.is_err() {
                    return;
                }
            }
        }));
    }

    pub fn remove_screenshot(&mut self, shot: Screenshot, cx: &mut Context<Self>) {
        let job = cx.background_spawn(async move { (remove_screenshot(&shot), shot) });
        cx.spawn(async move |this, cx| {
            let (result, shot) = job.await;
            let _ = this.update(cx, |this, cx| {
                this.gallery.message = Some(match result {
                    Ok(()) => {
                        if let Some(image) = this.gallery.thumbnails.remove(&shot.path) {
                            cx.drop_image(image, None);
                        }
                        "gallery.removed"
                    }
                    Err(error) => {
                        journal::note(format_args!("Could not move the screenshot: {error}"));
                        "gallery.failed"
                    }
                });
                this.refresh_gallery(cx);
                cx.notify();
            });
        })
        .detach();
    }
}

fn small_picture(path: &Path) -> Option<Arc<RenderImage>> {
    let (width, height) = THUMBNAIL;
    let Capture { width, height, pixels } = thumbnail(path, width, height).ok()?;
    drawable(Picture { width, height, pixels })
}
