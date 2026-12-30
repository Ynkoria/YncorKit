use gpui::*;
use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use super::editor::drawable;
use super::{MainWindow, Page};
use yncorkit_notebook::{Video, remove_video, videos};
use yncorkit_platform::journal;
use yncorkit_platform::screen::Capture;
use yncorkit_video::{Details, Picture, cover};

const COVER: (u32, u32) = (440, 260);

#[derive(Default)]
pub struct Videos {
    pub list: Option<Vec<Video>>,
    pub covers: HashMap<PathBuf, Cover>,
    pub message: Option<&'static str>,
    pub is_unreadable: bool,
    loading: Option<Task<()>>,
}

pub struct Cover {
    pub image: Arc<RenderImage>,
    pub details: Details,
}

impl Videos {
    fn show(&mut self, found: io::Result<Vec<Video>>, wanted: usize) -> Vec<PathBuf> {
        self.is_unreadable = found.is_err();
        let found = self.list.insert(found.unwrap_or_default());
        let shown = found.iter().take(wanted).map(|video| video.path.clone());
        shown.filter(|path| !self.covers.contains_key(path)).collect()
    }
}

impl MainWindow {
    pub fn refresh_videos(&mut self, cx: &mut Context<Self>) {
        self.update_preview(cx);
        if !matches!(self.page, Page::Videos | Page::Editor | Page::Saved) || self.streaming() {
            let message = self.videos.message.filter(|_| self.page != Page::Videos);
            for cover in std::mem::take(&mut self.videos).covers.into_values() {
                cx.drop_image(cover.image, None);
            }
            self.videos.message = message;
            self.rest_editor(cx);
            return;
        }
        if self.page == Page::Editor {
            self.wake_editor(cx);
        } else {
            self.rest_editor(cx);
        }
        let job = cx.background_spawn(async { videos() });
        self.videos.loading = Some(cx.spawn(async move |this, cx| {
            let found = job.await;
            let Ok(missing) = this.update(cx, |this, cx| {
                cx.notify();
                let wanted = this.pictures_wanted();
                this.videos.show(found, wanted)
            }) else {
                return;
            };
            for path in missing {
                let source = path.clone();
                let job = cx.background_spawn(async move { read_cover(&source) });
                let Some(cover) = job.await else {
                    continue;
                };
                let updated = this.update(cx, |this, cx| {
                    this.videos.covers.insert(path, cover);
                    cx.notify();
                });
                if updated.is_err() {
                    return;
                }
            }
        }));
    }

    pub fn remove_video(&mut self, video: Video, cx: &mut Context<Self>) {
        let job = cx.background_spawn(async move { (remove_video(&video), video) });
        cx.spawn(async move |this, cx| {
            let (result, video) = job.await;
            let _ = this.update(cx, |this, cx| {
                this.videos.message = Some(match result {
                    Ok(()) => {
                        if let Some(cover) = this.videos.covers.remove(&video.path) {
                            cx.drop_image(cover.image, None);
                        }
                        "video.removed"
                    }
                    Err(error) => {
                        journal::note(format_args!("Could not move the video: {error}"));
                        "video.not_removed"
                    }
                });
                this.refresh_videos(cx);
                cx.notify();
            });
        })
        .detach();
    }
}

fn read_cover(path: &Path) -> Option<Cover> {
    let (details, picture) = cover(path, COVER).ok()?;
    Some(Cover { image: drawable(picture)?, details })
}

pub fn capture_of(picture: Picture) -> Capture {
    let Picture { width, height, pixels } = picture;
    Capture { width, height, pixels }
}
