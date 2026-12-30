use gpui::*;
use std::sync::Arc;
use crate::main_window::MainWindow;
use yncorkit_editor::Piece;
use yncorkit_platform::journal;
use yncorkit_video::wave;

impl MainWindow {
    pub fn read_waves(&mut self, piece: &Piece, cx: &mut Context<Self>) {
        for track in &piece.tracks {
            let path = track.path.to_path_buf();
            let source = path.clone();
            let job = cx.background_spawn(async move { wave(&source) });
            cx.spawn(async move |this, cx| {
                let found = job.await;
                let _ = this.update(cx, |this, cx| match (found, &mut this.editor) {
                    (Ok(wave), Some(editor)) => {
                        editor.waves.insert(path, Arc::new(wave));
                        cx.notify();
                    }
                    (Err(error), _) => {
                        journal::note(format_args!("Could not draw the sound: {error}"));
                    }
                    _ => {}
                });
            })
            .detach();
        }
    }
}
