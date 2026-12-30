use crate::Mod;
use yncorkit_plugins::package::{Files, content, join, read_unsigned};

const FILE: &str = "mod.toml";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    NotAMod,
    BadContent,
}

pub fn write(made: &Mod) -> Option<Vec<u8>> {
    let text = toml::to_string(made).ok()?;
    let files = Files::from([(FILE.to_owned(), text.into_bytes())]);
    join(&content(&files)?, "")
}

pub fn read(data: &[u8]) -> Result<Mod, Problem> {
    let files = read_unsigned(data).map_err(|_| Problem::NotAMod)?;
    let file = files.get(FILE).filter(|_| files.len() == 1).ok_or(Problem::NotAMod)?;
    let text = std::str::from_utf8(file).map_err(|_| Problem::BadContent)?;
    let made: Mod = toml::from_str(text).map_err(|_| Problem::BadContent)?;
    if made.check().is_err() || !made.has_valid_values() {
        return Err(Problem::BadContent);
    }
    Ok(made)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Group, Start, Step, examples};

    fn pack(text: &str) -> Vec<u8> {
        let files = Files::from([(FILE.to_owned(), text.as_bytes().to_vec())]);
        content(&files).and_then(|content| join(&content, "")).unwrap_or_default()
    }

    #[test]
    fn every_piece_survives_saving() {
        let start = Start::NewFile { folder: crate::Folder::Downloads };
        let pieces = Group::ALL.iter().flat_map(|group| group.pieces());
        let steps: Vec<_> = pieces.filter_map(|piece| piece.step(true)).collect();
        let inside = Step::Repeat { times: 2, steps: vec![Step::Mute, Step::Wait { minutes: 1 }] };
        let all = Mod { name: "Örnek \"mod\"".to_owned(), start, steps: [vec![inside], steps].concat() };
        for made in examples(str::to_owned).into_iter().chain([all]) {
            let saved = write(&made).unwrap_or_default();
            assert_eq!(read(&saved), Ok(made));
        }
    }

    #[test]
    fn a_file_with_unknown_or_impossible_content_is_refused() {
        let start = "name = \"a\"\nstart = { when = \"wheel\" }\n";
        assert!(read(&pack(start)).is_ok());
        for wrong in [
            "risk = 0\n",
            "steps = [{ do = \"run_command\", text = \"x\" }]\n",
            "steps = [{ do = \"recycle_file\" }]\n",
            "steps = [{ do = \"volume\", percent = 900 }]\n",
            "steps = [{ do = \"wait\", minutes = 0 }]\n",
        ] {
            assert_eq!(read(&pack(&format!("{start}{wrong}"))), Err(Problem::BadContent), "{wrong}");
        }
        assert_eq!(read(b"something else"), Err(Problem::NotAMod));
    }
}
