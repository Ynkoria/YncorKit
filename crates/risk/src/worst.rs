use crate::{Assessment, Level, Operation, Reason};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Worst {
    WindowsBreaks,
    FilesLost,
    FileDamaged,
    DiskFails,
    FilesMoved,
    SettingWrong,
    WorkInterrupted,
    SlowStart,
    WorkRepeated,
}

impl Worst {
    pub const ALL: [Self; 9] = [
        Self::WindowsBreaks,
        Self::FilesLost,
        Self::FileDamaged,
        Self::DiskFails,
        Self::FilesMoved,
        Self::SettingWrong,
        Self::WorkInterrupted,
        Self::SlowStart,
        Self::WorkRepeated,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::WindowsBreaks => "windows_breaks",
            Self::FilesLost => "files_lost",
            Self::FileDamaged => "file_damaged",
            Self::DiskFails => "disk_fails",
            Self::FilesMoved => "files_moved",
            Self::SettingWrong => "setting_wrong",
            Self::WorkInterrupted => "work_interrupted",
            Self::SlowStart => "slow_start",
            Self::WorkRepeated => "work_repeated",
        }
    }
}

impl Assessment {
    pub fn worst(&self) -> Option<Worst> {
        let personal = self.has(Reason::Personal);
        let worst = [
            (self.level == Level::Forbidden, Worst::WindowsBreaks),
            (personal && self.does(Operation::DeleteFile), Worst::FilesLost),
            (self.does(Operation::ChangeFile), Worst::FileDamaged),
            (self.has(Reason::DiskProblem), Worst::DiskFails),
            (personal && self.does(Operation::MoveFile), Worst::FilesMoved),
            (self.does(Operation::ChangeSetting), Worst::SettingWrong),
            (self.has(Reason::Redoable), Worst::WorkRepeated),
            (self.does(Operation::Interrupt), Worst::WorkInterrupted),
            (self.does(Operation::DeleteFile), Worst::SlowStart),
            (self.level == Level::High, Worst::WorkRepeated),
        ];
        worst.into_iter().find_map(|(applies, worst)| applies.then_some(worst))
    }
}
