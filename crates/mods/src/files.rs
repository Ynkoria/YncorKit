use crate::Folder;
use std::fs;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use yncorkit_platform::folders;

const HIDDEN_OR_SYSTEM: u32 = 2 | 4;
const UNFINISHED: [&str; 5] = ["crdownload", "part", "partial", "download", "tmp"];

impl Folder {
    pub fn path(self) -> Option<PathBuf> {
        let path = match self {
            Self::Downloads => folders::downloads(),
            Self::Desktop => folders::desktop(),
            Self::Documents => folders::documents(),
            Self::Pictures => folders::pictures(),
            Self::Music => folders::music(),
            Self::Videos => folders::videos(),
        };
        path.ok()
    }
}

pub fn names_in(folder: &Path) -> Vec<(String, bool)> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let names = entries.map(|entry| {
        let name = entry.file_name().to_string_lossy().into_owned();
        let is_file = entry.metadata().is_ok_and(|details| {
            details.is_file() && details.file_attributes() & HIDDEN_OR_SYSTEM == 0
        });
        let kind = name.rsplit_once('.').map(|(_, kind)| kind.to_ascii_lowercase());
        let is_unfinished = kind.is_some_and(|kind| UNFINISHED.contains(&kind.as_str()));
        (name, is_file && !is_unfinished)
    });
    names.collect()
}
