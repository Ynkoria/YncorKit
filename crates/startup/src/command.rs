use std::path::{Path, PathBuf};
use yncorkit_platform::startup::expand;

pub fn program_of(command: &str) -> Option<PathBuf> {
    find_program(&expand(command), |path| path.is_file())
}

fn find_program(command: &str, exists: impl Fn(&Path) -> bool) -> Option<PathBuf> {
    let command = command.trim();
    if let Some(quoted) = command.strip_prefix('"') {
        return quoted.split('"').next().map(PathBuf::from).filter(|path| exists(path));
    }
    let ends = command.match_indices(' ').map(|(index, _)| index).chain([command.len()]);
    ends.flat_map(|end| {
        let path = &command[..end];
        [PathBuf::from(path), PathBuf::from(format!("{path}.exe"))]
    })
    .find(|path| path.is_absolute() && exists(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(command: &str) -> Option<PathBuf> {
        let files = ["C:\\Program Files\\Chat\\chat.exe", "C:\\Tools\\sync.exe"].map(PathBuf::from);
        find_program(command, |path| files.iter().any(|file| file == path))
    }

    #[test]
    fn the_program_is_separated_from_its_options() {
        let chat = Some(PathBuf::from("C:\\Program Files\\Chat\\chat.exe"));
        assert_eq!(found("\"C:\\Program Files\\Chat\\chat.exe\" --hidden"), chat);
        assert_eq!(found("C:\\Program Files\\Chat\\chat.exe --hidden"), chat);
        assert_eq!(found("C:\\Tools\\sync /quiet"), Some("C:\\Tools\\sync.exe".into()));
        assert_eq!(found("sync.exe"), None);
        assert_eq!(found("\"C:\\Gone\\gone.exe\""), None);
        assert_eq!(found(""), None);
    }
}
