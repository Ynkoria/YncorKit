use serde::{Deserialize, Serialize};

pub const MAX_TEXT: usize = 200;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mod {
    pub name: String,
    pub start: Start,
    #[serde(default)]
    pub steps: Vec<Step>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "when", rename_all = "snake_case", deny_unknown_fields)]
pub enum Start {
    Wheel,
    Shortcut { number: u32 },
    Time { hour: u32, minute: u32 },
    NewFile { folder: Folder },
    LowBattery { percent: u32 },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case", deny_unknown_fields)]
pub enum Step {
    If {
        condition: Condition,
        #[serde(default)]
        then: Vec<Step>,
        #[serde(default)]
        otherwise: Vec<Step>,
    },
    Repeat {
        times: u32,
        #[serde(default)]
        steps: Vec<Step>,
    },
    Wait { minutes: u32 },
    Ask { text: String },
    Notify { text: String },
    Note { text: String },
    CopyText { text: String },
    OpenFolder { folder: Folder },
    OpenPage { address: String },
    Volume { percent: u32 },
    Mute,
    OpenProgram { name: String },
    MoveFile { folder: Folder },
    CopyFile { folder: Folder },
    RenameFile { before: String },
    RecycleFile,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "is", rename_all = "snake_case", deny_unknown_fields)]
pub enum Condition {
    FileKind { kind: FileKind },
    BatteryBelow { percent: u32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Folder {
    Downloads,
    Desktop,
    Documents,
    Pictures,
    Music,
    Videos,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileKind {
    Picture,
    Video,
    Music,
    Document,
    Archive,
}

impl Start {
    pub fn runs_by_itself(self) -> bool {
        matches!(self, Self::Time { .. } | Self::NewFile { .. } | Self::LowBattery { .. })
    }

    pub fn watched_folder(self) -> Option<Folder> {
        match self {
            Self::NewFile { folder } => Some(folder),
            _ => None,
        }
    }
}

impl Step {
    pub fn lists(&self) -> Vec<&Vec<Step>> {
        match self {
            Self::If { then, otherwise, .. } => vec![then, otherwise],
            Self::Repeat { steps, .. } => vec![steps],
            _ => Vec::new(),
        }
    }

    pub fn needs_file(&self) -> bool {
        match self {
            Self::If { condition, .. } => matches!(condition, Condition::FileKind { .. }),
            Self::MoveFile { .. }
            | Self::CopyFile { .. }
            | Self::RenameFile { .. }
            | Self::RecycleFile => true,
            _ => false,
        }
    }
}

impl Folder {
    pub const ALL: [Self; 6] = [
        Self::Downloads,
        Self::Desktop,
        Self::Documents,
        Self::Pictures,
        Self::Music,
        Self::Videos,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Downloads => "downloads",
            Self::Desktop => "desktop",
            Self::Documents => "documents",
            Self::Pictures => "pictures",
            Self::Music => "music",
            Self::Videos => "videos",
        }
    }
}

impl FileKind {
    pub const ALL: [Self; 5] =
        [Self::Picture, Self::Video, Self::Music, Self::Document, Self::Archive];

    pub fn name(self) -> &'static str {
        match self {
            Self::Picture => "picture",
            Self::Video => "video",
            Self::Music => "music",
            Self::Document => "document",
            Self::Archive => "archive",
        }
    }

    pub fn includes(self, file: &str) -> bool {
        let types: &[&str] = match self {
            Self::Picture => {
                &["jpg", "jpeg", "png", "gif", "webp", "bmp", "heic", "avif", "tif", "tiff", "svg"]
            }
            Self::Video => &["mp4", "mkv", "mov", "avi", "webm", "wmv", "m4v"],
            Self::Music => &["mp3", "wav", "flac", "ogg", "m4a", "aac", "wma", "opus"],
            Self::Document => &[
                "pdf", "doc", "docx", "txt", "rtf", "odt", "xls", "xlsx", "ods", "csv", "ppt",
                "pptx", "odp", "md", "epub",
            ],
            Self::Archive => &["zip", "rar", "7z", "tar", "gz", "xz"],
        };
        let file_type = file.rsplit_once('.').map(|(_, file_type)| file_type.to_ascii_lowercase());
        file_type.is_some_and(|file_type| types.contains(&file_type.as_str()))
    }
}
