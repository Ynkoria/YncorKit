use crate::audio::{Blend, Mixer};
use crate::recorder::{Order, level_place};
use super::separate::Separate;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use yncorkit_video::clock::Clock;
use yncorkit_video::writer::Writer;
use yncorkit_video::{Quality, Result, SoundKind};

pub struct Sounds {
    mixer: Mixer,
    blend: Blend,
    files: Vec<Separate>,
    path: PathBuf,
    quality: Quality,
    is_wanted: bool,
}

impl Sounds {
    pub fn open(order: &Order) -> Result<Self> {
        let kinds = order.sound_kinds();
        let mixer = Mixer::open(&kinds, order);
        let separate = kinds.iter().filter(|kind| mixer.has(**kind));
        let files = separate.map(|kind| Separate::create(*kind, kind.beside(&order.path), order.quality));
        Ok(Self {
            files: files.collect::<Result<_>>()?,
            mixer,
            blend: Blend::default(),
            path: order.path.clone(),
            quality: order.quality,
            is_wanted: !kinds.is_empty(),
        })
    }

    pub fn is_wanted(&self) -> bool {
        self.is_wanted
    }

    pub fn show_levels(&self, levels: &[AtomicU32; 2]) {
        let mut highest = [0; 2];
        for (kind, peak) in self.mixer.peaks() {
            let place = level_place(kind);
            highest[place] = peak.max(highest[place]);
        }
        for (level, peak) in levels.iter().zip(highest) {
            level.store(peak, Relaxed);
        }
    }

    pub fn has_only_app(&self) -> bool {
        self.mixer.has_only_app()
    }

    pub fn has_microphone(&self) -> bool {
        self.mixer.was_open(SoundKind::Microphone)
    }

    pub fn read(&mut self, clock: &Clock) {
        self.mixer.read(clock);
    }

    pub fn write(&mut self, writer: &Writer, position: i64, is_last: bool) -> Result<()> {
        if !self.is_wanted() {
            return Ok(());
        }
        let Some(taken) = self.mixer.take(position, is_last) else {
            return Ok(());
        };
        writer.write_sound(taken.place, &self.blend.join(&taken.parts, taken.count))?;
        for (kind, sound) in taken.parts {
            let place = self.files.iter().position(|file| file.kind == kind);
            let file = match place {
                Some(place) => &self.files[place],
                None => {
                    let path = kind.beside(&self.path);
                    self.files.push(Separate::create(kind, path, self.quality)?);
                    &self.files[self.files.len() - 1]
                }
            };
            file.write(taken.place, sound);
        }
        Ok(())
    }

    pub fn finish(self) -> Result<()> {
        let mut result = Ok(());
        for file in self.files {
            let (kind, path) = (file.kind, file.path.clone());
            let finished = file.finish();
            if self.mixer.was_open(kind) {
                result = result.and(finished);
            } else {
                let _ = fs::remove_file(path);
            }
        }
        result
    }
}
