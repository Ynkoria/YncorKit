use std::fs;
use std::io::{Write, self};
use std::path::Path;
use std::sync::{Mutex, PoisonError};

static TURN: Mutex<()> = Mutex::new(());

pub fn write(path: &Path, content: &str) -> io::Result<()> {
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let draft = path.with_extension("tmp");
    let mut file = fs::File::create(&draft)?;
    file.write_all(content.as_bytes())?;
    file.sync_all()?;
    drop(file);
    fs::rename(draft, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_write_keeps_the_old_content() {
        let folder = std::env::temp_dir().join(format!("yncorkit-safe-{}", std::process::id()));
        let path = folder.join("inside").join("settings.toml");
        assert!(write(&path, "first").is_ok());
        assert!(write(&path, "second").is_ok());
        assert_eq!(fs::read_to_string(&path).ok().as_deref(), Some("second"));
        assert!(!path.with_extension("tmp").exists());
        assert!(fs::create_dir(path.with_extension("tmp")).is_ok());
        assert!(write(&path, "third").is_err());
        assert_eq!(fs::read_to_string(&path).ok().as_deref(), Some("second"));
        let _ = fs::remove_dir_all(&folder);
    }
}
