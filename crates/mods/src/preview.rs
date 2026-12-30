use crate::files::names_in;
use crate::{Condition, Folder, Mod, Step};
use std::collections::{HashMap, HashSet};
use yncorkit_platform::load::battery;

const MAX_FILES: usize = 500;
const MAX_WORK: usize = 100_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    MoveFile(Folder),
    CopyFile(Folder),
    RenameFile(String),
    RecycleFile,
    NameTaken,
    Notify(String),
    Note(String),
    CopyText(String),
    OpenFolder(Folder),
    OpenPage(String),
    Volume(u32),
    Mute,
    OpenProgram(String),
    Ask(String),
    Wait(u32),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Preview {
    pub files: Option<usize>,
    pub was_cut: bool,
    pub effects: Vec<(Effect, usize)>,
}

#[derive(Default)]
struct World {
    files: Vec<String>,
    was_cut: bool,
    names: HashMap<Folder, HashSet<String>>,
    battery: Option<u32>,
}

struct Trial {
    world: World,
    file: Option<(Folder, String)>,
    work: usize,
    result: Preview,
}

pub fn preview(made: &Mod) -> Preview {
    try_in(made, World::read(made))
}

fn try_in(made: &Mod, mut world: World) -> Preview {
    let watched = made.start.watched_folder();
    let files = std::mem::take(&mut world.files);
    let result = Preview {
        files: watched.map(|_| files.len()),
        was_cut: world.was_cut,
        effects: Vec::new(),
    };
    let mut trial = Trial { world, file: None, work: 0, result };
    match watched {
        Some(folder) => {
            for file in files {
                trial.file = Some((folder, file));
                trial.run(&made.steps);
            }
        }
        None => trial.run(&made.steps),
    }
    trial.result
}

impl World {
    fn read(made: &Mod) -> Self {
        let watched = made.start.watched_folder();
        let mut used = watched.into_iter().collect();
        find_folders(&made.steps, &mut used);
        let mut world = Self {
            battery: battery().map(|battery| u32::from(battery.percent)),
            ..Self::default()
        };
        for folder in used {
            let names = folder.path().map(|path| names_in(&path)).unwrap_or_default();
            world.names.insert(folder, names.iter().map(|(name, _)| name.to_lowercase()).collect());
            if Some(folder) == watched {
                let files = names.into_iter().filter(|(_, is_ready)| *is_ready);
                world.files = files.map(|(name, _)| name).take(MAX_FILES + 1).collect();
                world.was_cut = world.files.len() > MAX_FILES;
                world.files.truncate(MAX_FILES);
            }
        }
        world
    }
}

impl Trial {
    fn run(&mut self, steps: &[Step]) {
        for step in steps {
            self.work += 1;
            if self.work > MAX_WORK {
                self.result.was_cut = true;
                return;
            }
            self.step(step);
        }
    }

    fn step(&mut self, step: &Step) {
        let effect = match step {
            Step::If { condition, then, otherwise } => {
                return self.run(if self.is_true(*condition) { then } else { otherwise });
            }
            Step::Repeat { times, steps } => {
                return (0..*times).for_each(|_| self.run(steps));
            }
            Step::MoveFile { folder } => self.move_file(*folder),
            Step::CopyFile { folder } => self.copy_file(*folder),
            Step::RenameFile { before } => self.rename_file(before),
            Step::RecycleFile => self.leave().map(|_| Effect::RecycleFile),
            Step::Wait { minutes } => Some(Effect::Wait(*minutes)),
            Step::Ask { text } => Some(Effect::Ask(text.clone())),
            Step::Notify { text } => Some(Effect::Notify(text.clone())),
            Step::Note { text } => Some(Effect::Note(text.clone())),
            Step::CopyText { text } => Some(Effect::CopyText(text.clone())),
            Step::OpenFolder { folder } => Some(Effect::OpenFolder(*folder)),
            Step::OpenPage { address } => Some(Effect::OpenPage(address.clone())),
            Step::Volume { percent } => Some(Effect::Volume(*percent)),
            Step::Mute => Some(Effect::Mute),
            Step::OpenProgram { name } => Some(Effect::OpenProgram(name.clone())),
        };
        let Some(effect) = effect else {
            return;
        };
        match self.result.effects.iter_mut().find(|(known, _)| *known == effect) {
            Some((_, count)) => *count += 1,
            None => self.result.effects.push((effect, 1)),
        }
    }

    fn is_true(&self, condition: Condition) -> bool {
        match condition {
            Condition::FileKind { kind } => {
                self.file.as_ref().is_some_and(|(_, name)| kind.includes(name))
            }
            Condition::BatteryBelow { percent } => {
                self.world.battery.is_some_and(|battery| battery < percent)
            }
        }
    }

    fn arrive(&mut self, folder: Folder, name: &str) -> bool {
        self.world.names.entry(folder).or_default().insert(name.to_lowercase())
    }

    fn leave(&mut self) -> Option<(Folder, String)> {
        let (folder, name) = self.file.take()?;
        self.world.names.entry(folder).or_default().remove(&name.to_lowercase());
        Some((folder, name))
    }

    fn put(&mut self, folder: Folder, name: String, effect: Effect) -> Option<Effect> {
        if !self.arrive(folder, &name) {
            return Some(Effect::NameTaken);
        }
        self.leave()?;
        self.file = Some((folder, name));
        Some(effect)
    }

    fn move_file(&mut self, folder: Folder) -> Option<Effect> {
        let (_, name) = self.file.clone().filter(|(current, _)| *current != folder)?;
        self.put(folder, name, Effect::MoveFile(folder))
    }

    fn rename_file(&mut self, before: &str) -> Option<Effect> {
        let (folder, name) = self.file.clone()?;
        self.put(folder, format!("{before}{name}"), Effect::RenameFile(before.to_owned()))
    }

    fn copy_file(&mut self, folder: Folder) -> Option<Effect> {
        let (_, name) = self.file.clone().filter(|(current, _)| *current != folder)?;
        Some(if self.arrive(folder, &name) { Effect::CopyFile(folder) } else { Effect::NameTaken })
    }
}

fn find_folders(steps: &[Step], used: &mut Vec<Folder>) {
    for step in steps {
        if let Step::MoveFile { folder } | Step::CopyFile { folder } = step
            && !used.contains(folder)
        {
            used.push(*folder);
        }
        for steps in step.lists() {
            find_folders(steps, used);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FileKind, Start, examples};

    const NEW_FILE: Start = Start::NewFile { folder: Folder::Downloads };

    fn world(files: &[&str], pictures: &[&str]) -> World {
        let names = |names: &[&str]| names.iter().map(|name| name.to_lowercase()).collect();
        World {
            files: files.iter().map(|name| (*name).to_owned()).collect(),
            names: [(Folder::Downloads, names(files)), (Folder::Pictures, names(pictures))].into(),
            battery: Some(15),
            ..World::default()
        }
    }

    fn effects(start: Start, steps: Vec<Step>, world: World) -> Vec<(Effect, usize)> {
        try_in(&Mod { name: String::new(), start, steps }, world).effects
    }

    #[test]
    fn the_downloads_example_only_moves_pictures_with_a_free_name() {
        let made = examples(str::to_owned).remove(0);
        let result = try_in(&made, world(&["a.JPG", "b.png", "c.zip"], &["B.png"]));
        assert_eq!(result.files, Some(3));
        let message = Effect::Notify("mods.example.downloads_message".to_owned());
        assert_eq!(
            result.effects,
            [(Effect::MoveFile(Folder::Pictures), 1), (message, 2), (Effect::NameTaken, 1)]
        );
    }

    #[test]
    fn a_moved_file_keeps_its_new_place_and_name() {
        let steps = vec![
            Step::RenameFile { before: "x-".to_owned() },
            Step::MoveFile { folder: Folder::Pictures },
            Step::MoveFile { folder: Folder::Pictures },
            Step::RecycleFile,
        ];
        let expected = [
            (Effect::RenameFile("x-".to_owned()), 1),
            (Effect::MoveFile(Folder::Pictures), 1),
            (Effect::RecycleFile, 1),
        ];
        assert_eq!(effects(NEW_FILE, steps, world(&["a.png"], &["a.png"])), expected);
    }

    #[test]
    fn decisions_and_repeats_are_followed() {
        let low = |percent| Step::If {
            condition: Condition::BatteryBelow { percent },
            then: vec![Step::Mute],
            otherwise: vec![Step::Volume { percent: 40 }],
        };
        let steps = vec![Step::Repeat { times: 3, steps: vec![low(20)] }, low(10)];
        let expected = [(Effect::Mute, 3), (Effect::Volume(40), 1)];
        assert_eq!(effects(Start::Wheel, steps, world(&[], &[])), expected);
        assert!(FileKind::ALL.iter().all(|kind| !kind.includes("name")));
    }

    #[test]
    fn a_very_long_trial_stops() {
        let inside = (0..4).fold(Step::Mute, |step, _| Step::Repeat { times: 20, steps: vec![step] });
        let made = Mod { name: String::new(), start: Start::Wheel, steps: vec![inside] };
        assert!(try_in(&made, World::default()).was_cut);
    }
}
