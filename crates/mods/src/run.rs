use crate::check::is_name_part;
use crate::{Condition, Effect, Folder, Mod, Step};
use std::fs;
use std::path::{Path, PathBuf};
use yncorkit_platform::file::{FoundFile, is_local_file};
use yncorkit_platform::recycle_bin;
use yncorkit_platform::transfer::{Refused, copy_to, move_to};

const MAX_WORK: usize = 10_000;

pub trait Host {
    fn folder(&self, folder: Folder) -> Option<PathBuf>;
    fn battery(&self) -> Option<u32>;
    fn may_continue(&self) -> bool;
    fn show(&mut self, effect: &Effect) -> bool;
    fn placed(&mut self, file: &Path);
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moved {
    pub from: PathBuf,
    pub to: PathBuf,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub changed: usize,
    pub skipped: usize,
    pub failed: usize,
    pub was_stopped: bool,
    pub moved: Vec<Moved>,
}

struct Run<'a, H> {
    host: &'a mut H,
    file: Option<PathBuf>,
    work: usize,
    report: Report,
}

pub fn run(made: &Mod, files: &[PathBuf], host: &mut impl Host) -> Report {
    let mut run = Run { host, file: None, work: 0, report: Report::default() };
    if made.check().is_err() || !made.has_valid_values() || made.unfinished() > 0 {
        run.report.failed = 1;
        return run.report;
    }
    if made.start.watched_folder().is_none() {
        run.report.was_stopped = !run.steps(&made.steps);
        return run.report;
    }
    for file in files {
        run.file = Some(file.clone());
        if !run.steps(&made.steps) {
            run.report.was_stopped = true;
            break;
        }
    }
    run.report
}

pub fn undo(moved: &[Moved]) -> (usize, Vec<Moved>) {
    let mut left = Vec::new();
    for step in moved.iter().rev() {
        if move_to(&step.to, &step.from).is_err() {
            left.push(step.clone());
        }
    }
    left.reverse();
    (moved.len() - left.len(), left)
}

impl<H: Host> Run<'_, H> {
    fn steps(&mut self, steps: &[Step]) -> bool {
        steps.iter().all(|step| {
            self.work += 1;
            self.work <= MAX_WORK && self.host.may_continue() && self.step(step)
        })
    }

    fn step(&mut self, step: &Step) -> bool {
        let effect = match step {
            Step::If { condition, then, otherwise } => {
                return self.steps(if self.is_true(*condition) { then } else { otherwise });
            }
            Step::Repeat { times, steps } => return (0..*times).all(|_| self.steps(steps)),
            Step::MoveFile { folder } => return self.transfer(*folder, true),
            Step::CopyFile { folder } => return self.transfer(*folder, false),
            Step::RenameFile { before } => return self.rename(before),
            Step::RecycleFile => return self.recycle(),
            Step::Ask { text } => return self.host.show(&Effect::Ask(text.clone())),
            Step::Wait { minutes } => return self.host.show(&Effect::Wait(*minutes)),
            Step::Notify { text } => Effect::Notify(text.clone()),
            Step::Note { text } => Effect::Note(text.clone()),
            Step::CopyText { text } => Effect::CopyText(text.clone()),
            Step::OpenFolder { folder } => Effect::OpenFolder(*folder),
            Step::OpenPage { address } => Effect::OpenPage(address.clone()),
            Step::Volume { percent } => Effect::Volume(*percent),
            Step::Mute => Effect::Mute,
            Step::OpenProgram { name } => Effect::OpenProgram(name.clone()),
        };
        if !self.host.show(&effect) {
            self.report.failed += 1;
        }
        true
    }

    fn is_true(&self, condition: Condition) -> bool {
        match condition {
            Condition::FileKind { kind } => {
                let name = self.file.as_ref().and_then(|file| file.file_name());
                name.is_some_and(|name| kind.includes(&name.to_string_lossy()))
            }
            Condition::BatteryBelow { percent } => {
                self.host.battery().is_some_and(|battery| battery < percent)
            }
        }
    }

    fn note(&mut self, result: Result<(), Refused>) -> bool {
        match result {
            Ok(()) => {
                self.report.changed += 1;
                return true;
            }
            Err(Refused::NameTaken) => self.report.skipped += 1,
            Err(Refused::NotAllowed) => self.report.failed += 1,
        }
        false
    }

    fn put(&mut self, from: PathBuf, to: PathBuf) {
        let result = move_to(&from, &to);
        if self.note(result) {
            self.host.placed(&to);
            self.report.moved.push(Moved { from, to: to.clone() });
            self.file = Some(to);
        }
    }

    fn transfer(&mut self, folder: Folder, moves: bool) -> bool {
        let Some(file) = self.file.clone() else {
            return true;
        };
        let (Some(folder), Some(name)) = (self.host.folder(folder), file.file_name()) else {
            self.report.failed += 1;
            return true;
        };
        let to = folder.join(name);
        if to == file {
            return true;
        }
        if moves {
            self.put(file, to);
        } else {
            let result = copy_to(&file, &to);
            if self.note(result) {
                self.host.placed(&to);
            }
        }
        true
    }

    fn rename(&mut self, before: &str) -> bool {
        let Some(file) = self.file.clone().filter(|_| is_name_part(before)) else {
            return true;
        };
        if let Some(name) = file.file_name() {
            let to = file.with_file_name(format!("{before}{}", name.to_string_lossy()));
            self.put(file, to);
        }
        true
    }

    fn recycle(&mut self) -> bool {
        let Some(path) = self.file.take() else {
            return true;
        };
        let found = fs::symlink_metadata(&path).ok().filter(is_local_file).and_then(|details| {
            let modified = details.modified().ok()?;
            Some(FoundFile { path: path.clone(), size: details.len(), modified })
        });
        let sent = found.zip(path.parent()).map(|(found, root)| recycle_bin::send(&found, root));
        match sent {
            Some(Ok(_)) => self.report.changed += 1,
            _ => self.report.failed += 1,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Start, examples};

    struct Fake {
        root: PathBuf,
        shown: Vec<Effect>,
        placed: usize,
        answer: bool,
    }

    impl Host for Fake {
        fn folder(&self, folder: Folder) -> Option<PathBuf> {
            Some(self.root.join(folder.name()))
        }

        fn battery(&self) -> Option<u32> {
            Some(50)
        }

        fn may_continue(&self) -> bool {
            true
        }

        fn show(&mut self, effect: &Effect) -> bool {
            self.shown.push(effect.clone());
            self.answer
        }

        fn placed(&mut self, _: &Path) {
            self.placed += 1;
        }
    }

    fn fake(name: &str) -> Fake {
        let root = std::env::temp_dir().join(format!("yncorkit-run-{name}-{}", std::process::id()));
        for folder in [Folder::Downloads, Folder::Pictures] {
            assert!(fs::create_dir_all(root.join(folder.name())).is_ok());
        }
        Fake { root, shown: Vec::new(), placed: 0, answer: true }
    }

    #[test]
    fn pictures_move_without_writing_over_and_come_back() {
        let mut host = fake("move");
        let (from, to) = (host.root.join("downloads"), host.root.join("pictures"));
        for name in ["a.png", "b.jpg", "c.zip"] {
            assert!(fs::write(from.join(name), name).is_ok());
        }
        assert!(fs::write(to.join("b.jpg"), "older").is_ok());
        let files = ["a.png", "b.jpg", "c.zip"].map(|name| from.join(name));
        let report = run(&examples(str::to_owned).remove(0), &files, &mut host);
        assert_eq!((report.changed, report.skipped, report.failed), (1, 1, 0));
        assert_eq!((host.shown.len(), host.placed), (2, 1));
        assert!(to.join("a.png").exists() && from.join("b.jpg").exists() && from.join("c.zip").exists());
        assert_eq!(fs::read_to_string(to.join("b.jpg")).ok().as_deref(), Some("older"));
        assert_eq!(undo(&report.moved), (1, Vec::new()));
        assert!(from.join("a.png").exists() && !to.join("a.png").exists());
        let _ = fs::remove_dir_all(&host.root);
    }

    #[test]
    fn a_no_ends_the_mod_and_an_unfinished_mod_never_starts() {
        let mut host = fake("ask");
        host.answer = false;
        let steps = vec![Step::Ask { text: "?".to_owned() }, Step::Mute];
        let made = Mod { name: String::new(), start: Start::Wheel, steps };
        let report = run(&made, &[], &mut host);
        assert!(report.was_stopped);
        assert_eq!(host.shown, [Effect::Ask("?".to_owned())]);
        let empty = Step::Notify { text: String::new() };
        let made = Mod { steps: vec![Step::Mute, empty], ..made };
        assert_eq!(run(&made, &[], &mut host).failed, 1);
        assert_eq!(host.shown.len(), 1);
        let _ = fs::remove_dir_all(&host.root);
    }
}
