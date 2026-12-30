use crate::{Condition, FileKind, Folder, Start, Step};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Start,
    Decide,
    Show,
    Windows,
    File,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    Wheel,
    Shortcut,
    Time,
    NewFile,
    LowBattery,
    If,
    Repeat,
    Wait,
    Ask,
    Notify,
    Note,
    CopyText,
    OpenFolder,
    OpenPage,
    Volume,
    Mute,
    OpenProgram,
    MoveFile,
    CopyFile,
    RenameFile,
    RecycleFile,
}

impl Group {
    pub const ALL: [Self; 5] =
        [Self::Start, Self::Decide, Self::Show, Self::Windows, Self::File];

    pub fn name(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Decide => "decide",
            Self::Show => "show",
            Self::Windows => "windows",
            Self::File => "file",
        }
    }

    pub fn pieces(self) -> &'static [Piece] {
        match self {
            Self::Start => &[
                Piece::Wheel,
                Piece::Shortcut,
                Piece::Time,
                Piece::NewFile,
                Piece::LowBattery,
            ],
            Self::Decide => &[Piece::If, Piece::Repeat, Piece::Wait, Piece::Ask],
            Self::Show => &[
                Piece::Notify,
                Piece::Note,
                Piece::CopyText,
                Piece::OpenFolder,
                Piece::OpenPage,
            ],
            Self::Windows => &[Piece::Volume, Piece::Mute, Piece::OpenProgram],
            Self::File => {
                &[Piece::MoveFile, Piece::CopyFile, Piece::RenameFile, Piece::RecycleFile]
            }
        }
    }
}

impl Piece {
    pub fn name(self) -> &'static str {
        match self {
            Self::Wheel => "wheel",
            Self::Shortcut => "shortcut",
            Self::Time => "time",
            Self::NewFile => "new_file",
            Self::LowBattery => "low_battery",
            Self::If => "if",
            Self::Repeat => "repeat",
            Self::Wait => "wait",
            Self::Ask => "ask",
            Self::Notify => "notify",
            Self::Note => "note",
            Self::CopyText => "copy_text",
            Self::OpenFolder => "open_folder",
            Self::OpenPage => "open_page",
            Self::Volume => "volume",
            Self::Mute => "mute",
            Self::OpenProgram => "open_program",
            Self::MoveFile => "move_file",
            Self::CopyFile => "copy_file",
            Self::RenameFile => "rename_file",
            Self::RecycleFile => "recycle_file",
        }
    }

    pub fn group(self) -> Group {
        let holds = |group: &Group| group.pieces().contains(&self);
        Group::ALL.into_iter().find(holds).unwrap_or(Group::Show)
    }

    pub fn start(self) -> Option<Start> {
        match self {
            Self::Wheel => Some(Start::Wheel),
            Self::Shortcut => Some(Start::Shortcut { number: 1 }),
            Self::Time => Some(Start::Time { hour: 9, minute: 0 }),
            Self::NewFile => Some(Start::NewFile { folder: Folder::Downloads }),
            Self::LowBattery => Some(Start::LowBattery { percent: 20 }),
            _ => None,
        }
    }

    pub fn step(self, has_file: bool) -> Option<Step> {
        let text = String::new();
        Some(match self {
            Self::If => {
                let condition = if has_file {
                    Condition::FileKind { kind: FileKind::Picture }
                } else {
                    Condition::BatteryBelow { percent: 20 }
                };
                Step::If { condition, then: Vec::new(), otherwise: Vec::new() }
            }
            Self::Repeat => Step::Repeat { times: 2, steps: Vec::new() },
            Self::Wait => Step::Wait { minutes: 5 },
            Self::Ask => Step::Ask { text },
            Self::Notify => Step::Notify { text },
            Self::Note => Step::Note { text },
            Self::CopyText => Step::CopyText { text },
            Self::OpenFolder => Step::OpenFolder { folder: Folder::Documents },
            Self::OpenPage => Step::OpenPage { address: "https://".to_owned() },
            Self::Volume => Step::Volume { percent: 50 },
            Self::Mute => Step::Mute,
            Self::OpenProgram => Step::OpenProgram { name: text },
            Self::MoveFile => Step::MoveFile { folder: Folder::Pictures },
            Self::CopyFile => Step::CopyFile { folder: Folder::Documents },
            Self::RenameFile => Step::RenameFile { before: text },
            Self::RecycleFile => Step::RecycleFile,
            Self::Wheel | Self::Shortcut | Self::Time | Self::NewFile | Self::LowBattery => {
                return None;
            }
        })
    }
}

impl From<Start> for Piece {
    fn from(start: Start) -> Self {
        match start {
            Start::Wheel => Self::Wheel,
            Start::Shortcut { .. } => Self::Shortcut,
            Start::Time { .. } => Self::Time,
            Start::NewFile { .. } => Self::NewFile,
            Start::LowBattery { .. } => Self::LowBattery,
        }
    }
}

impl From<&Step> for Piece {
    fn from(step: &Step) -> Self {
        match step {
            Step::If { .. } => Self::If,
            Step::Repeat { .. } => Self::Repeat,
            Step::Wait { .. } => Self::Wait,
            Step::Ask { .. } => Self::Ask,
            Step::Notify { .. } => Self::Notify,
            Step::Note { .. } => Self::Note,
            Step::CopyText { .. } => Self::CopyText,
            Step::OpenFolder { .. } => Self::OpenFolder,
            Step::OpenPage { .. } => Self::OpenPage,
            Step::Volume { .. } => Self::Volume,
            Step::Mute => Self::Mute,
            Step::OpenProgram { .. } => Self::OpenProgram,
            Step::MoveFile { .. } => Self::MoveFile,
            Step::CopyFile { .. } => Self::CopyFile,
            Step::RenameFile { .. } => Self::RenameFile,
            Step::RecycleFile => Self::RecycleFile,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_piece_makes_itself() {
        for group in Group::ALL {
            for piece in group.pieces() {
                assert_eq!(piece.group(), group);
                match piece.start() {
                    Some(start) => assert_eq!(Piece::from(start), *piece),
                    None => {
                        let made = piece.step(true).map(|step| Piece::from(&step));
                        assert_eq!(made, Some(*piece));
                    }
                }
            }
        }
    }
}
