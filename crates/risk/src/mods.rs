use crate::operation::{HIGHEST_ALLOWED, MAX_SCORE, SHARE_OF_OTHERS};
use crate::{Level, Operation};

const AUTOMATIC: u32 = 10;
const MOST_FROM_OTHERS: u32 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModRisk {
    pub highest: Option<Operation>,
    pub automatic: u32,
    pub others: u32,
    pub score: u32,
    pub level: Level,
}

impl ModRisk {
    pub fn of(operations: &[Operation], runs_by_itself: bool) -> Self {
        let points = operations.iter().map(|operation| operation.points());
        let highest = operations.iter().copied().max_by_key(|operation| operation.points());
        let base = highest.map_or(0, Operation::points);
        let rest = points.sum::<u32>() - base;
        let others = (rest / SHARE_OF_OTHERS).min(MOST_FROM_OTHERS);
        let automatic = if runs_by_itself && base > 0 { AUTOMATIC } else { 0 };
        let score = if base >= MAX_SCORE {
            MAX_SCORE
        } else {
            (base + automatic + others).min(HIGHEST_ALLOWED)
        };
        Self {
            highest: highest.filter(|_| base > 0),
            automatic,
            others,
            score,
            level: Level::of(score),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moving_files_by_itself_is_medium_however_long_the_mod_is() {
        let one = ModRisk::of(&[Operation::Read, Operation::MoveFile], true);
        assert_eq!((one.score, one.level), (45, Level::Medium));
        let many = ModRisk::of(&[Operation::MoveFile; 50], true);
        assert_eq!((many.score, many.level), (55, Level::Medium));
    }

    #[test]
    fn one_dangerous_step_decides_the_level() {
        let deleting = ModRisk::of(&[Operation::DeleteFile, Operation::MoveFile], true);
        assert_eq!((deleting.score, deleting.level), (98, Level::High));
        let forbidden = ModRisk::of(&[Operation::ChangeWindowsFile], false);
        assert_eq!((forbidden.score, forbidden.level), (100, Level::Forbidden));
    }

    #[test]
    fn showing_something_has_no_risk_even_by_itself() {
        let calm = ModRisk::of(&[Operation::Read; 4], true);
        assert_eq!((calm.score, calm.highest, calm.level), (0, None, Level::Low));
        assert_eq!(ModRisk::of(&[], true).score, 0);
    }
}
