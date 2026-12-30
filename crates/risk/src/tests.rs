use super::*;

fn level(step: Step, disk_problem: bool) -> Level {
    Assessment::of(&[step], disk_problem).level
}

#[test]
fn deleting_and_changing_files_is_always_high_and_moving_is_less() {
    let level = |operation| level(Step::new(operation), false);
    assert_eq!(level(Operation::Read), Level::Low);
    assert_eq!(level(Operation::MoveFile), Level::Medium);
    assert_eq!(level(Operation::ChangeFile), Level::High);
    assert_eq!(level(Operation::DeleteFile), Level::High);
    assert_eq!(level(Operation::ChangeWindowsFile), Level::Forbidden);
}

#[test]
fn details_raise_the_score() {
    let moving = Step { undo: Undo::Possible, personal: true, ..Step::new(Operation::MoveFile) };
    assert_eq!(Assessment::of(&[moving], false).score, 45);
    assert_eq!(Assessment::of(&[moving], true).score, 70);
    let setting = Step::new(Operation::ChangeSetting);
    assert_eq!(level(Step { undo: Undo::Possible, ..setting }, false), Level::Medium);
    assert_eq!(level(Step { undo: Undo::Impossible, ..setting }, false), Level::High);
    assert_eq!(Assessment::of(&[setting], true), Assessment::of(&[setting], false));
}

#[test]
fn the_highest_step_is_the_base_and_the_others_add_to_it() {
    let steps = [Operation::MoveFile, Operation::DeleteFile, Operation::Read].map(Step::new);
    let assessment = Assessment::of(&steps, false);
    assert_eq!(assessment.score, 88);
    assert_eq!(assessment.operations[0], Operation::DeleteFile);
    let many = [Step::new(Operation::MoveFile); 12];
    assert_eq!(Assessment::of(&many, false).level, Level::High);
    assert_eq!(Assessment::of(&[], false).score, 0);
}

#[test]
fn only_forbidden_work_reaches_the_full_score() {
    let worst = Step {
        undo: Undo::Impossible,
        personal: true,
        redoable: true,
        administrator: true,
        ..Step::new(Operation::DeleteFile)
    };
    assert_eq!(Assessment::of(&[worst; 40], true).score, 99);
    let forbidden = [worst, Step::new(Operation::ChangeWindowsFile)];
    assert_eq!(Assessment::of(&forbidden, false).score, MAX_SCORE);
}

#[test]
fn an_undo_is_not_promised_when_one_step_has_none() {
    let moving = Step { undo: Undo::Possible, ..Step::new(Operation::MoveFile) };
    let deleting = Step { undo: Undo::Impossible, ..Step::new(Operation::DeleteFile) };
    assert_eq!(Assessment::of(&[moving, deleting], false).reasons, [Reason::NoUndo]);
}

#[test]
fn permanently_deleted_files_are_never_called_undoable() {
    let moving = Step { undo: Undo::Possible, ..Step::new(Operation::MoveFile) };
    let temporary = Step::new(Operation::DeleteFile);
    let cookies = Step { undo: Undo::Impossible, ..temporary };
    let undoing = |steps: &[Step]| Assessment::of(steps, false).undoing;
    assert_eq!(undoing(&[moving]), Undoing::Whole);
    assert_eq!(undoing(&[moving, temporary]), Undoing::Partly);
    assert_eq!(undoing(&[cookies, moving]), Undoing::Partly);
    assert_eq!(undoing(&[temporary]), Undoing::Never);
    assert_eq!(undoing(&[temporary, cookies]), Undoing::Never);
    assert_eq!(undoing(&[Step::new(Operation::Interrupt)]), Undoing::Unneeded);
}

#[test]
fn every_high_risk_says_what_can_go_wrong() {
    for operation in Operation::ALL {
        for undo in [Undo::Unneeded, Undo::Possible, Undo::Impossible] {
            for flags in 0..16 {
                let [personal, redoable, administrator, disk_problem] =
                    [1, 2, 4, 8].map(|flag| flags & flag != 0);
                let step = Step { operation, undo, personal, redoable, administrator };
                for count in [1, 60] {
                    let assessment = Assessment::of(&vec![step; count], disk_problem);
                    let explained = assessment.worst().is_some();
                    assert!(assessment.level < Level::High || explained, "{step:?}");
                }
            }
        }
    }
}

#[test]
fn high_risk_waits_for_consent_and_forbidden_never_runs() {
    let allowed = |operation| {
        let assessment = Assessment::of(&[Step::new(operation)], false);
        [false, true].map(|consent| assessment.allows(consent))
    };
    assert_eq!(allowed(Operation::Read), [true, true]);
    assert_eq!(allowed(Operation::MoveFile), [true, true]);
    assert_eq!(allowed(Operation::DeleteFile), [false, true]);
    assert_eq!(allowed(Operation::ChangeWindowsFile), [false, false]);
}

#[test]
fn reading_is_told_only_when_nothing_else_happens() {
    let told = |operations: &[Operation]| {
        let steps: Vec<_> = operations.iter().map(|operation| Step::new(*operation)).collect();
        Assessment::of(&steps, false).told_operations().collect::<Vec<_>>()
    };
    assert_eq!(told(&[Operation::Read, Operation::MoveFile]), [Operation::MoveFile]);
    assert_eq!(told(&[Operation::Read]), [Operation::Read]);
}
