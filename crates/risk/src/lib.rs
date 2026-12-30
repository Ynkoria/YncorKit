mod mods;
mod operation;
#[cfg(test)]
mod tests;
mod worst;

pub use mods::ModRisk;
pub use operation::{MAX_SCORE, Operation, Reason};
pub use worst::Worst;

use operation::{HIGH_SCORE, HIGHEST_ALLOWED, MEDIUM_SCORE, SHARE_OF_OTHERS};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Undo {
    Unneeded,
    Possible,
    Impossible,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Undoing {
    Unneeded,
    Whole,
    Partly,
    Never,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub operation: Operation,
    pub undo: Undo,
    pub personal: bool,
    pub redoable: bool,
    pub administrator: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Low,
    Medium,
    High,
    Forbidden,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Assessment {
    pub level: Level,
    pub score: u32,
    pub operations: Vec<Operation>,
    pub reasons: Vec<Reason>,
    pub undoing: Undoing,
}

impl Level {
    pub const ALL: [Self; 4] = [Self::Low, Self::Medium, Self::High, Self::Forbidden];

    pub fn name(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Forbidden => "forbidden",
        }
    }

    fn of(score: u32) -> Self {
        match score {
            MAX_SCORE.. => Self::Forbidden,
            HIGH_SCORE.. => Self::High,
            MEDIUM_SCORE.. => Self::Medium,
            _ => Self::Low,
        }
    }
}

impl Undoing {
    fn of(steps: &[Step]) -> Self {
        let is_lost = steps.iter().any(|step| step.is_lost());
        let is_kept = steps.iter().any(|step| step.undo == Undo::Possible);
        match (is_kept, is_lost) {
            (true, true) => Self::Partly,
            (true, false) => Self::Whole,
            (false, true) => Self::Never,
            (false, false) => Self::Unneeded,
        }
    }
}

impl Step {
    pub fn new(operation: Operation) -> Self {
        Self {
            operation,
            undo: Undo::Unneeded,
            personal: false,
            redoable: false,
            administrator: false,
        }
    }

    fn is_lost(self) -> bool {
        match self.undo {
            Undo::Unneeded => self.operation == Operation::DeleteFile,
            Undo::Possible => false,
            Undo::Impossible => true,
        }
    }

    fn reasons(self, disk_problem: bool) -> impl Iterator<Item = Reason> {
        let reasons = [
            (self.personal, Reason::Personal),
            (self.redoable, Reason::Redoable),
            (self.undo == Undo::Possible, Reason::CanUndo),
            (self.undo == Undo::Impossible, Reason::NoUndo),
            (self.administrator, Reason::Administrator),
            (disk_problem && self.operation.uses_disk(), Reason::DiskProblem),
        ];
        reasons.into_iter().filter_map(|(applies, reason)| applies.then_some(reason))
    }

    fn score(self, disk_problem: bool) -> u32 {
        let points = self.operation.points();
        if points >= MAX_SCORE {
            return MAX_SCORE;
        }
        let extra: u32 = self.reasons(disk_problem).map(Reason::points).sum();
        (points + extra).min(HIGHEST_ALLOWED)
    }
}

impl Assessment {
    pub fn of(steps: &[Step], disk_problem: bool) -> Self {
        let scores = steps.iter().map(|step| step.score(disk_problem));
        let highest = scores.clone().max().unwrap_or_default();
        let others = scores.sum::<u32>() - highest;
        let score = if highest >= MAX_SCORE {
            MAX_SCORE
        } else {
            (highest + others / SHARE_OF_OTHERS).min(HIGHEST_ALLOWED)
        };
        let mut operations: Vec<_> = steps.iter().map(|step| step.operation).collect();
        operations.sort_by_key(|operation| std::cmp::Reverse(*operation));
        operations.dedup();
        let mut reasons: Vec<_> = steps.iter().flat_map(|step| step.reasons(disk_problem)).collect();
        reasons.sort();
        reasons.dedup();
        if reasons.contains(&Reason::NoUndo) {
            reasons.retain(|reason| *reason != Reason::CanUndo);
        }
        Self { level: Level::of(score), score, operations, reasons, undoing: Undoing::of(steps) }
    }

    pub fn has(&self, reason: Reason) -> bool {
        self.reasons.contains(&reason)
    }

    pub fn does(&self, operation: Operation) -> bool {
        self.operations.contains(&operation)
    }

    pub fn told_operations(&self) -> impl Iterator<Item = Operation> + '_ {
        let only_reads = self.operations.iter().all(|operation| *operation == Operation::Read);
        self.operations.iter().copied().filter(move |operation| only_reads || *operation != Operation::Read)
    }

    pub fn needs_consent(&self) -> bool {
        self.level == Level::High
    }

    pub fn allows(&self, consent: bool) -> bool {
        match self.level {
            Level::Low | Level::Medium => true,
            Level::High => consent,
            Level::Forbidden => false,
        }
    }
}
