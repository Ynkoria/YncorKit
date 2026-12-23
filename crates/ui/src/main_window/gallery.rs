use gpui::*;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use super::{MainWindow, Page};
use yncorkit_notebook::{Screenshot, remove_screenshot, screenshots, thumbnail};

pub const MAX_SHOWN: usize = 60;
const THUMBNAIL: (u32, u32) = (440, 260);

#[derive(Default)]
pub struct Gallery {
    pub screenshots: Vec<Screenshot>,
    pub thumbnails: HashMap<PathBuf, Arc<Image>>,
    pub message: Option<&'static str>,
    pub is_unreadable: bool,
    loading: Option<Task<()>>,
}

impl MainWindow {
    pub fn refresh_gallery(&mut self, cx: &mut Context<Self>) {
        if self.page != Page::Screenshots || self.streaming() {
            for image in std::mem::take(&mut self.gallery).thumbnails.into_values() {
                image.remove_asset(cx);
            }
            return;
        }
        let screenshots = screenshots();
        self.gallery.is_unreadable = screenshots.is_err();
        self.gallery.screenshots = screenshots.unwrap_or_default();
        let shown = self.gallery.screenshots.iter().take(MAX_SHOWN).map(|shot| shot.path.clone());
        let missing: Vec<_> =
            shown.filter(|path| !self.gallery.thumbnails.contains_key(path)).collect();
        self.gallery.loading = Some(cx.spawn(async move |this, cx| {
            for path in missing {
                let source = path.clone();
                let (width, height) = THUMBNAIL;
                let job = cx.background_spawn(async move { thumbnail(&source, width, height) });
                let png = job.await;
                let updated = this.update(cx, |this, cx| {
                    if let Ok(png) = png {
                        let image = Arc::new(Image::from_bytes(ImageFormat::Png, png));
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
                            image.remove_asset(cx);
                        }
                        "gallery.removed"
                    }
                    Err(error) => {
                        eprintln!("Could not move the screenshot: {error}");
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
