use gpui::*;
use std::fs;
use std::path::{Path, PathBuf};
use super::{MainWindow, Notice};
use yncorkit_notebook::{forget_video, keep_video, unfinished_videos};
use yncorkit_platform::journal;
use yncorkit_video::{Result, SoundKind, repack};

impl MainWindow {
    pub fn recover_videos(&self, cx: &mut Context<Self>) {
        let paths = unfinished_videos();
        if paths.is_empty() {
            return;
        }
        let job = cx.background_spawn(async move { recover_all(&paths) });
        cx.spawn(async move |this, cx| {
            if job.await {
                let _ = this.update(cx, |this, cx| {
                    let text = this.text("video.cut_short");
                    this.notice = Some(Notice { text, is_problem: false });
                    this.refresh_videos(cx);
                    cx.notify();
                });
            }
        })
        .detach();
    }
}

fn recover_all(paths: &[PathBuf]) -> bool {
    paths.iter().filter_map(|path| recover(path)).count() > 0
}

pub fn recover(path: &Path) -> Option<PathBuf> {
    if path.extension().is_none_or(|extension| extension != "mp4") {
        forget_video(path);
        return None;
    }
    let mended = repack(path).and_then(|is_readable| {
        if is_readable {
            mend_sounds(path)?;
        }
        Ok(is_readable)
    });
    let kept = match mended {
        Ok(true) => keep_video(path).map_err(|error| error.to_string()),
        Ok(false) => {
            forget_video(path);
            return None;
        }
        Err(error) => Err(error.to_string()),
    };
    if let Err(problem) = &kept {
        journal::note(format_args!("Could not recover the video yet: {problem}"));
    }
    kept.ok()
}

pub fn mend_sounds(video: &Path) -> Result<()> {
    for (_, sound) in SoundKind::found_beside(video) {
        if !repack(&sound)? {
            fs::remove_file(sound)?;
        }
    }
    Ok(())
}
