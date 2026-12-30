pub const MAX_SCORE: u32 = 100;
pub const HIGHEST_ALLOWED: u32 = 99;
pub const HIGH_SCORE: u32 = 60;
pub const MEDIUM_SCORE: u32 = 20;
pub const SHARE_OF_OTHERS: u32 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Operation {
    Read,
    RefreshRecord,
    SmallChange,
    OpenPage,
    CopyFile,
    StartService,
    OpenProgram,
    Interrupt,
    MoveFile,
    RemoveJob,
    ChangeSetting,
    ChangeFile,
    DeleteFile,
    ChangeWindowsFile,
}

impl Operation {
    pub const ALL: [Self; 14] = [
        Self::Read,
        Self::RefreshRecord,
        Self::SmallChange,
        Self::OpenPage,
        Self::CopyFile,
        Self::StartService,
        Self::OpenProgram,
        Self::Interrupt,
        Self::MoveFile,
        Self::RemoveJob,
        Self::ChangeSetting,
        Self::ChangeFile,
        Self::DeleteFile,
        Self::ChangeWindowsFile,
    ];

    pub fn points(self) -> u32 {
        match self {
            Self::Read => 0,
            Self::RefreshRecord | Self::SmallChange => 5,
            Self::OpenPage => 10,
            Self::CopyFile | Self::StartService => 15,
            Self::OpenProgram | Self::Interrupt => 20,
            Self::MoveFile => 35,
            Self::RemoveJob => 40,
            Self::ChangeSetting => 50,
            Self::ChangeFile => 75,
            Self::DeleteFile => 85,
            Self::ChangeWindowsFile => MAX_SCORE,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::RefreshRecord => "refresh_record",
            Self::SmallChange => "small_change",
            Self::OpenPage => "open_page",
            Self::CopyFile => "copy_file",
            Self::StartService => "start_service",
            Self::OpenProgram => "open_program",
            Self::Interrupt => "interrupt",
            Self::MoveFile => "move_file",
            Self::RemoveJob => "remove_job",
            Self::ChangeSetting => "change_setting",
            Self::ChangeFile => "change_file",
            Self::DeleteFile => "delete_file",
            Self::ChangeWindowsFile => "change_windows_file",
        }
    }

    pub fn uses_disk(self) -> bool {
        matches!(self, Self::CopyFile | Self::MoveFile | Self::ChangeFile | Self::DeleteFile)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reason {
    Personal,
    Redoable,
    CanUndo,
    NoUndo,
    Administrator,
    DiskProblem,
}

impl Reason {
    pub const ALL: [Self; 6] = [
        Self::Personal,
        Self::Redoable,
        Self::CanUndo,
        Self::NoUndo,
        Self::Administrator,
        Self::DiskProblem,
    ];

    pub fn points(self) -> u32 {
        match self {
            Self::CanUndo => 0,
            Self::Redoable => 5,
            Self::Personal | Self::NoUndo | Self::Administrator => 10,
            Self::DiskProblem => 25,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Personal => "personal",
            Self::Redoable => "redoable",
            Self::CanUndo => "can_undo",
            Self::NoUndo => "no_undo",
            Self::Administrator => "administrator",
            Self::DiskProblem => "disk_problem",
        }
    }
}
