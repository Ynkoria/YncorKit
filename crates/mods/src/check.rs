use crate::{Condition, Folder, MAX_TEXT, Mod, Start, Step};

const MAX_DEPTH: usize = 4;
const MAX_STEPS: usize = 60;
const MAX_NAME: usize = 60;
pub const MAX_WAIT: u32 = 24 * 60;
pub const MAX_TIMES: u32 = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Misfit {
    NeedsFile,
    FileIsGone,
    InsideItself,
    TooDeep,
    TooLong,
    NoPlace,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum File {
    None,
    Here,
    Gone,
}

impl Misfit {
    pub const ALL: [Self; 6] = [
        Self::NeedsFile,
        Self::FileIsGone,
        Self::InsideItself,
        Self::TooDeep,
        Self::TooLong,
        Self::NoPlace,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::NeedsFile => "needs_file",
            Self::FileIsGone => "file_is_gone",
            Self::InsideItself => "inside_itself",
            Self::TooDeep => "too_deep",
            Self::TooLong => "too_long",
            Self::NoPlace => "no_place",
        }
    }
}

impl Mod {
    pub fn check(&self) -> Result<(), Misfit> {
        if count(&self.steps, 0)? > MAX_STEPS {
            return Err(Misfit::TooLong);
        }
        let file = if self.start.watched_folder().is_some() { File::Here } else { File::None };
        walk(&self.steps, file).map(|_| ())
    }

    pub fn has_valid_values(&self) -> bool {
        let start = match self.start {
            Start::Wheel | Start::NewFile { .. } => true,
            Start::Shortcut { number } => (1..=9).contains(&number),
            Start::Time { hour, minute } => hour < 24 && minute < 60,
            Start::LowBattery { percent } => (1..=100).contains(&percent),
        };
        self.name.chars().count() <= MAX_NAME && start && self.steps.iter().all(is_valid)
    }

    pub fn unfinished(&self) -> usize {
        unfinished(&self.steps, self.start.watched_folder())
    }
}

impl Step {
    pub fn is_finished(&self, watched: Option<Folder>) -> bool {
        match self {
            Self::Ask { text }
            | Self::Notify { text }
            | Self::Note { text }
            | Self::CopyText { text } => !text.trim().is_empty(),
            Self::OpenPage { address } => is_page(address),
            Self::OpenProgram { name } => !name.is_empty(),
            Self::MoveFile { folder } | Self::CopyFile { folder } => Some(*folder) != watched,
            Self::RenameFile { before } => is_name_part(before),
            Self::If { then, otherwise, .. } => !(then.is_empty() && otherwise.is_empty()),
            Self::Repeat { steps, .. } => !steps.is_empty(),
            _ => true,
        }
    }
}

fn unfinished(steps: &[Step], watched: Option<Folder>) -> usize {
    let own = |step: &Step| usize::from(!step.is_finished(watched));
    let inside = |step: &Step| -> usize {
        step.lists().into_iter().map(|steps| unfinished(steps, watched)).sum()
    };
    steps.iter().map(|step| own(step) + inside(step)).sum()
}

fn count(steps: &[Step], depth: usize) -> Result<usize, Misfit> {
    if depth > MAX_DEPTH {
        return Err(Misfit::TooDeep);
    }
    let lists = steps.iter().flat_map(Step::lists);
    lists.map(|steps| count(steps, depth + 1)).try_fold(steps.len(), |sum, more| Ok(sum + more?))
}

fn walk(steps: &[Step], file: File) -> Result<File, Misfit> {
    steps.iter().try_fold(file, |file, step| {
        if step.needs_file() {
            match file {
                File::None => return Err(Misfit::NeedsFile),
                File::Gone => return Err(Misfit::FileIsGone),
                File::Here => {}
            }
        }
        match step {
            Step::RecycleFile => Ok(File::Gone),
            Step::If { then, otherwise, .. } => {
                let ends = [walk(then, file)?, walk(otherwise, file)?];
                Ok(if ends.contains(&File::Gone) { File::Gone } else { file })
            }
            Step::Repeat { steps, .. } => walk(steps, walk(steps, file)?),
            _ => Ok(file),
        }
    })
}

fn is_valid(step: &Step) -> bool {
    let is_short = |text: &str| text.chars().count() <= MAX_TEXT;
    let own = match step {
        Step::If { condition: Condition::BatteryBelow { percent }, .. } => {
            (1..=100).contains(percent)
        }
        Step::Repeat { times, .. } => (1..=MAX_TIMES).contains(times),
        Step::Wait { minutes } => (1..=MAX_WAIT).contains(minutes),
        Step::Volume { percent } => *percent <= 100,
        Step::Ask { text: value }
        | Step::Notify { text: value }
        | Step::Note { text: value }
        | Step::CopyText { text: value }
        | Step::OpenPage { address: value }
        | Step::OpenProgram { name: value }
        | Step::RenameFile { before: value } => is_short(value),
        _ => true,
    };
    own && step.lists().into_iter().flatten().all(is_valid)
}

fn is_page(address: &str) -> bool {
    let host = address.strip_prefix("https://").or_else(|| address.strip_prefix("http://"));
    let is_plain = |letter: char| !letter.is_whitespace() && !letter.is_control();
    host.is_some_and(|host| {
        host.starts_with(|letter: char| letter.is_alphanumeric())
            && host.contains('.')
            && host.chars().all(is_plain)
    })
}

pub fn is_name_part(text: &str) -> bool {
    let is_allowed = |letter: char| !letter.is_control() && !r#"\/:*?"<>|"#.contains(letter);
    !text.trim().is_empty() && !text.starts_with([' ', '.']) && text.chars().all(is_allowed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FileKind;

    const NEW_FILE: Start = Start::NewFile { folder: Folder::Downloads };

    fn check(start: Start, steps: Vec<Step>) -> Option<Misfit> {
        Mod { name: String::new(), start, steps }.check().err()
    }

    #[test]
    fn file_steps_only_fit_under_a_new_file() {
        let moving = || Step::MoveFile { folder: Folder::Pictures };
        assert_eq!(check(NEW_FILE, vec![moving()]), None);
        assert_eq!(check(Start::Wheel, vec![moving()]), Some(Misfit::NeedsFile));
        let condition = Condition::FileKind { kind: FileKind::Video };
        let decision = Step::If { condition, then: Vec::new(), otherwise: Vec::new() };
        assert_eq!(check(Start::Wheel, vec![decision]), Some(Misfit::NeedsFile));
    }

    #[test]
    fn nothing_uses_a_file_after_it_was_recycled() {
        let moving = || Step::MoveFile { folder: Folder::Pictures };
        let gone = Some(Misfit::FileIsGone);
        assert_eq!(check(NEW_FILE, vec![Step::RecycleFile, moving()]), gone);
        assert_eq!(check(NEW_FILE, vec![moving(), Step::RecycleFile]), None);
        let again = Step::Repeat { times: 2, steps: vec![Step::RecycleFile] };
        assert_eq!(check(NEW_FILE, vec![again]), gone);
        let condition = Condition::BatteryBelow { percent: 5 };
        let maybe = Step::If { condition, then: vec![Step::RecycleFile], otherwise: Vec::new() };
        assert_eq!(check(NEW_FILE, vec![maybe, moving()]), gone);
    }

    #[test]
    fn a_mod_has_a_size_limit() {
        let deep = (0..5).fold(Step::Mute, |step, _| Step::Repeat { times: 2, steps: vec![step] });
        assert_eq!(check(Start::Wheel, vec![deep]), Some(Misfit::TooDeep));
        assert_eq!(check(Start::Wheel, vec![Step::Mute; 61]), Some(Misfit::TooLong));
    }

    #[test]
    fn values_that_cannot_work_are_unfinished() {
        let watched = Some(Folder::Downloads);
        let page = |address: &str| Step::OpenPage { address: address.to_owned() };
        for address in ["https://", "file:///C:/a.exe", "https://a b.com", "ms-settings:x"] {
            assert!(!page(address).is_finished(watched), "{address}");
        }
        assert!(page("https://example.com/a").is_finished(watched));
        for before in ["", "..", "a/b", "a\\b", "C:"] {
            assert!(!Step::RenameFile { before: before.to_owned() }.is_finished(watched));
        }
        assert!(!Step::MoveFile { folder: Folder::Downloads }.is_finished(watched));
        assert!(Step::MoveFile { folder: Folder::Music }.is_finished(watched));
    }
}
