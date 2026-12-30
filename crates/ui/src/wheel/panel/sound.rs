use crate::latest::Latest;
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use std::time::Duration;
use super::super::WheelWindow;
use super::{Panel, rows};
use yncorkit_platform::sound::{Change, Level, Source, change_level, read_levels};

const PAUSE: Duration = Duration::from_secs(1);

#[derive(Default)]
pub struct Sound {
    levels: Option<Vec<(Source, Level)>>,
    has_failed: bool,
    change_failed: bool,
    _reading: Option<Task<()>>,
    changes: Latest<(Source, bool), Change>,
}

impl Sound {
    pub fn start(cx: &mut Context<WheelWindow>) -> Self {
        let reading = cx.spawn(async move |this, cx| {
            loop {
                let Ok(before) = this.update(cx, |this, _| this.sound_changes()) else {
                    return;
                };
                let levels = cx.background_spawn(async { read_levels() }).await;
                let shown = this.update(cx, |this, cx| {
                    let is_old = before.is_none() || this.sound_changes() != before;
                    let Some(panel) = this.panel.as_mut().filter(|_| !is_old) else {
                        return;
                    };
                    let levels = levels.ok();
                    panel.sound.has_failed = levels.is_none();
                    if panel.sound.levels != levels {
                        panel.sound.levels = levels;
                    }
                    cx.notify();
                });
                if shown.is_err() {
                    return;
                }
                cx.background_executor().timer(PAUSE).await;
            }
        });
        Self {
            _reading: Some(reading),
            ..Self::default()
        }
    }
}

impl WheelWindow {
    pub fn sound_card(&self, panel: &Panel, cx: &mut Context<Self>) -> Div {
        let main = panel.main.read(cx);
        let heading = rows::heading(main.text("wheel.tool.sound"), None);
        let step = main.settings.tools.sound_step.clamp(1, 50);
        let is_hidden = main.streaming();
        let note = match &panel.sound.levels {
            _ if panel.sound.change_failed => Some(main.text("sound.change_failed")),
            None if panel.sound.has_failed => Some(main.text("sound.no_output")),
            Some(levels) if levels.len() == 1 => Some(main.text("sound.no_programs")),
            _ => None,
        };
        let levels = panel.sound.levels.clone().unwrap_or_default();
        let levels: Vec<_> = levels
            .into_iter()
            .enumerate()
            .map(|(index, (source, level))| {
                let name = match &source {
                    Source::Output => main.text("sound.output"),
                    Source::SystemSounds => main.text("sound.system"),
                    Source::Program(_) if is_hidden => main.counted_text("sound.program", index),
                    Source::Program(name) => name.clone().into(),
                };
                let mute = main.text(if level.muted { "sound.unmute" } else { "sound.mute" });
                let percent = main.counted_text("system.percent", level.volume as usize);
                (index, source, level, [name, mute, percent])
            })
            .collect();
        let list = levels
            .into_iter()
            .map(|(index, source, level, texts)| {
                self.sound_row(index, source, level, texts, step, cx)
            })
            .collect::<Vec<_>>();
        rows::card()
            .max_h_full()
            .child(heading)
            .child(
                div()
                    .id("sound_list")
                    .flex()
                    .flex_col()
                    .min_h_0()
                    .pb(px(5.))
                    .overflow_y_scroll()
                    .children(list),
            )
            .children(note.map(rows::note))
    }

    fn sound_row(
        &self,
        index: usize,
        source: Source,
        level: Level,
        [name, mute, percent]: [SharedString; 3],
        step: u32,
        cx: &mut Context<Self>,
    ) -> Div {
        let color = self.light();
        let dragged = source.clone();
        let slider = slider(
            ("volume", index),
            name.clone(),
            (100 / step + 1) as usize,
            ((level.volume + step / 2) / step) as usize,
            color,
            cx.listener(move |this, place: &usize, _, cx| {
                this.change_sound(&dragged, Change::Volume(*place as u32 * step), cx);
            }),
        );
        let icon = if level.muted { icon!("sound-off") } else { icon!("sound") };
        let mute = div()
            .id(("mute", index))
            .role(Role::Button)
            .aria_label(mute)
            .tab_index(0)
            .p(px(6.))
            .rounded(corner_size(6.))
            .cursor_pointer()
            .hover(|style| style.bg(shade(0x20)))
            .focus_visible(|style| style.bg(shade(0x20)))
            .child(icon.size(px(19.)).text_color(rgb(if level.muted { muted_color() } else { color })))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.change_sound(&source, Change::Muted(!level.muted), cx);
            }));
        rows::line()
            .child(mute)
            .child(title(13.5, name).w(px(130.)).truncate())
            .child(div().flex_1().when(level.muted, |area| area.opacity(0.45)).child(slider))
            .child(rows::faint(13.).w(px(40.)).text_right().child(percent))
    }

    fn sound_changes(&self) -> Option<u64> {
        let changes = &self.panel.as_ref()?.sound.changes;
        changes.is_idle().then(|| changes.changes())
    }

    fn change_sound(&mut self, source: &Source, change: Change, cx: &mut Context<Self>) {
        let Some(sound) = self.panel.as_mut().map(|panel| &mut panel.sound) else {
            return;
        };
        let known = sound.levels.iter_mut().flatten().find(|(known, _)| known == source);
        if let Some((_, level)) = known {
            match change {
                Change::Volume(volume) => level.volume = volume,
                Change::Muted(muted) => level.muted = muted,
            }
        }
        sound.changes.put((source.clone(), matches!(change, Change::Volume(_))), change);
        let changes = sound.changes.clone();
        let job = cx.background_spawn(async move {
            changes.run(|(source, _), change| change_level(source, *change).is_ok())
        });
        cx.spawn(async move |this, cx| {
            let Some(is_good) = job.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                if let Some(panel) = &mut this.panel {
                    panel.sound.change_failed = !is_good;
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }
}
