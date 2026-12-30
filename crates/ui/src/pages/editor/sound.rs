use crate::main_window::{Editor, MainWindow};
use crate::style::*;
use gpui::*;
use super::labelled;
use yncorkit_editor::Track;
use yncorkit_video::SoundKind;

const VOLUME_STEPS: usize = 11;
const VOLUME_STEP: usize = 10;

impl MainWindow {
    pub fn sound_tab(&self, editor: &Editor, cx: &mut Context<Self>) -> Div {
        let tracks = editor.piece().map_or(&[][..], |piece| &piece.tracks);
        let volumes: Vec<_> = tracks.iter().map(|track| self.volume(track, cx)).collect();
        let name = if volumes.is_empty() { "editor.no_sound" } else { "editor.volume_hint" };
        div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .children(volumes)
            .child(muted(12.).child(self.text(name)))
    }

    fn volume(&self, track: &Track, cx: &mut Context<Self>) -> Div {
        let kind = track.kind;
        let id = match kind {
            None => "volume",
            Some(SoundKind::Computer) => "volume_computer",
            Some(SoundKind::Microphone) => "volume_microphone",
            Some(SoundKind::App(name)) => name,
        };
        let name = self.track_name(kind);
        let change = cx.listener(move |this, step: &usize, _, cx| {
            let volume = (step * VOLUME_STEP) as u32;
            this.change_piece(id, cx, |piece| {
                let chosen = piece.tracks.iter_mut().filter(|track| track.kind == kind);
                chosen.for_each(|track| track.volume = volume);
            });
        });
        let used = track.volume as usize;
        let bar = slider(id, name.clone(), VOLUME_STEPS, used / VOLUME_STEP, highlight_color(), change);
        let percent = self.counted_text("system.percent", used);
        labelled(format!("{name} {percent}").into(), bar.w_full())
    }
    pub fn track_name(&self, kind: Option<SoundKind>) -> SharedString {
        match kind {
            None => self.text("editor.volume"),
            Some(SoundKind::Computer) => self.text("video.sound"),
            Some(SoundKind::Microphone) => self.text("video.microphone"),
            Some(SoundKind::App(name)) => name.into(),
        }
    }
}
