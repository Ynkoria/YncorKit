use gpui::*;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Duration;
use crate::main_window::MainWindow;
use yncorkit_notebook::{forget_video, keep_video, new_video};
use yncorkit_platform::journal;
use yncorkit_editor::{Film, Wish, export};
use yncorkit_video::Codec;

const LOOK: Duration = Duration::from_millis(200);

#[derive(Default)]
pub struct Export {
    percent: AtomicU32,
    is_cancelled: AtomicBool,
}

impl Export {
    pub fn percent(&self) -> usize {
        self.percent.load(Ordering::Relaxed) as usize
    }

    fn advance(&self, part: f32) -> bool {
        self.percent.store((part * 100.) as u32, Ordering::Relaxed);
        !self.is_cancelled.load(Ordering::Relaxed)
    }
}

impl MainWindow {
    pub fn export_film(&mut self, cx: &mut Context<Self>) {
        let Some(editor) = self.editor.as_mut().filter(|editor| editor.export.is_none()) else {
            return;
        };
        let Ok(path) = new_video() else {
            return self.show_problem("editor.failed", cx);
        };
        let wish = Wish {
            path,
            level: editor.level,
            rate: editor.rate,
            quality: editor.quality,
            codec: editor.is_compatible.then_some(Codec::H264),
        };
        let film = editor.film.clone();
        let current = Arc::new(Export::default());
        editor.play(false);
        editor.message = None;
        editor.export = Some(current.clone());
        let job = cx.background_spawn(async move { make(&film, &wish, &current) });
        let looking = look(cx);
        cx.spawn(async move |this, cx| {
            let result = job.await;
            drop(looking);
            let _ = this.update(cx, |this, cx| this.export_ended(result, cx));
        })
        .detach();
        cx.notify();
    }

    pub fn cancel_export(&mut self) {
        if let Some(export) = self.editor.as_ref().and_then(|editor| editor.export.as_ref()) {
            export.is_cancelled.store(true, Ordering::Relaxed);
        }
    }

    fn export_ended(&mut self, result: Result<bool, String>, cx: &mut Context<Self>) {
        let is_done = matches!(result, Ok(true));
        if let Some(editor) = &mut self.editor {
            editor.export = None;
            editor.is_saved |= is_done;
            editor.message = is_done.then_some("editor.exported");
        }
        if let Err(problem) = result {
            journal::note(format_args!("Could not save the new video: {problem}"));
            self.show_problem("editor.failed", cx);
        }
        self.refresh_videos(cx);
        cx.notify();
    }
}

fn make(film: &Film, wish: &Wish, current: &Export) -> Result<bool, String> {
    let result = export(film, wish, |part| current.advance(part));
    match result {
        Ok(true) => keep_video(&wish.path).map(|_| true).map_err(|error| error.to_string()),
        Ok(false) => {
            forget_video(&wish.path);
            Ok(false)
        }
        Err(error) => {
            forget_video(&wish.path);
            Err(error.to_string())
        }
    }
}

fn look(cx: &mut Context<MainWindow>) -> Task<()> {
    cx.spawn(async move |this, cx| {
        loop {
            cx.background_executor().timer(LOOK).await;
            if this.update(cx, |_, cx| cx.notify()).is_err() {
                return;
            }
        }
    })
}
