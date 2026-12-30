use crate::check::MAX_TIMES;
use crate::{Mod, Piece, Step};
use yncorkit_risk::{Assessment, ModRisk, Operation, Reason, Undoing};

impl Piece {
    pub fn operation(self) -> Operation {
        match self {
            Self::Note | Self::CopyText | Self::Volume | Self::Mute => Operation::SmallChange,
            Self::OpenFolder | Self::OpenPage => Operation::OpenPage,
            Self::CopyFile => Operation::CopyFile,
            Self::OpenProgram => Operation::OpenProgram,
            Self::MoveFile | Self::RenameFile => Operation::MoveFile,
            Self::RecycleFile => Operation::DeleteFile,
            _ => Operation::Read,
        }
    }
}

impl Mod {
    pub fn risk(&self) -> ModRisk {
        let mut operations = Vec::new();
        collect(&self.steps, 1, &mut operations);
        ModRisk::of(&operations, self.start.runs_by_itself())
    }
}

impl Mod {
    pub fn assessment(&self) -> Assessment {
        let risk = self.risk();
        let mut operations = Vec::new();
        collect(&self.steps, 1, &mut operations);
        operations.sort_by_key(|operation| std::cmp::Reverse(*operation));
        operations.dedup();
        let has_file = operations.iter().any(|operation| operation.uses_disk());
        let has_move = operations.contains(&Operation::MoveFile);
        let reasons = [
            (has_file, Reason::Personal),
            (has_move || operations.contains(&Operation::DeleteFile), Reason::CanUndo),
        ];
        let reasons = reasons.into_iter().filter_map(|(applies, reason)| applies.then_some(reason));
        let reasons: Vec<_> = reasons.collect();
        let can_undo = reasons.contains(&Reason::CanUndo);
        let undoing = if can_undo { Undoing::Whole } else { Undoing::Unneeded };
        Assessment { level: risk.level, score: risk.score, operations, reasons, undoing }
    }
}

fn collect(steps: &[Step], times: u32, operations: &mut Vec<Operation>) {
    for step in steps {
        let operation = Piece::from(step).operation();
        operations.extend(std::iter::repeat_n(operation, times as usize));
        let times = match step {
            Step::Repeat { times: more, .. } => (times * more).min(MAX_TIMES),
            _ => times,
        };
        for steps in step.lists() {
            collect(steps, times, operations);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{Folder, Mod, Start, Step};
    use yncorkit_risk::Level;

    #[test]
    fn the_score_comes_from_the_steps_inside_other_steps_too() {
        let steps = vec![Step::Repeat { times: 3, steps: vec![Step::RecycleFile] }];
        let start = Start::NewFile { folder: Folder::Downloads };
        let risk = Mod { name: String::new(), start, steps }.risk();
        assert_eq!((risk.score, risk.level), (99, Level::High));
        let calm = Mod { name: String::new(), start: Start::Wheel, steps: vec![Step::Mute] };
        assert_eq!((calm.risk().score, calm.risk().level), (5, Level::Low));
    }
}
