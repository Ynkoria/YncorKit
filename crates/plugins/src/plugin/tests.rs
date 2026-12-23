use minisign::{KeyAlgorithm, KeyPair};
use std::io::Cursor;
use super::*;

const MANIFEST: &str = "id = \"test\"\nversion = \"1.0.0\"\nneeds_app = \"0.1.0\"\nplaces = [\"user_temp\"]";
const PLAN: &str = "[[category]]\nname = \"temp\"\nplace = \"user_temp\"\ngroup = \"safe\"";

fn files() -> Files {
    [
        ("plugin.toml", MANIFEST),
        ("cleanup.toml", PLAN),
        ("icon.svg", "<svg/>"),
        ("locales/en.toml", "title = \"Test\""),
    ]
    .map(|(name, content)| (name.to_owned(), content.as_bytes().to_vec()))
    .into()
}

fn sign(files: &Files, pair: &KeyPair) -> Option<Vec<u8>> {
    let content = package::content(files)?;
    let signature = minisign::sign(None, &pair.sk, Cursor::new(&content), None, None).ok()?;
    package::join(&content, &signature.into_string())
}

#[test]
fn only_the_right_signature_is_accepted() -> Result<(), Box<dyn std::error::Error>> {
    let (pair, stranger) = (
        KeyPair::generate_unencrypted_keypair(KeyAlgorithm::Ed25519)?,
        KeyPair::generate_unencrypted_keypair(KeyAlgorithm::Ed25519)?,
    );
    let (key, other) = (pair.pk.to_base64(), stranger.pk.to_base64());
    let data = sign(&files(), &pair).ok_or("package")?;
    let open = |data: &[u8], keys: &[&str]| Plugin::from_package(data, keys).map(|plugin| plugin.manifest.id);
    assert_eq!(open(&data, &[&key]), Ok("test".to_owned()));
    assert_eq!(open(&data, &[&other, &key]), Ok("test".to_owned()));
    assert_eq!(open(&data, &[&other]), Err(Error::BadSignature));
    assert_eq!(open(&data, &[]), Err(Error::NoKey));
    for index in 0..data.len() {
        let mut changed = data.clone();
        changed[index] ^= 1;
        let accepted = open(&changed, &[&key]).is_ok();
        assert!(!accepted || is_in_comment(&data, index), "byte {index}");
    }
    for length in 0..data.len() {
        assert!(open(&data[..length], &[&key]).is_err());
    }
    Ok(())
}

fn is_in_comment(data: &[u8], index: usize) -> bool {
    let first_line = data.iter().position(|byte| *byte == b'\n').unwrap_or_default();
    (6..first_line).contains(&index)
}

#[test]
fn incomplete_or_unexpected_content_is_refused() {
    let without = |name: &str| {
        let mut files = files();
        files.remove(name);
        Plugin::from_files(files, false).err()
    };
    for name in ["plugin.toml", "cleanup.toml", "icon.svg", "locales/en.toml"] {
        assert_eq!(without(name), Some(Error::BadContent), "{name}");
    }
    let with = |name: &str, content: &str| {
        let mut files = files();
        files.insert(name.to_owned(), content.as_bytes().to_vec());
        Plugin::from_files(files, false).err()
    };
    assert_eq!(with("extra.toml", ""), Some(Error::BadContent));
    assert_eq!(with("cleanup.toml", &PLAN.replace("user_temp", "downloads")), Some(Error::BadContent));
    assert_eq!(with("plugin.toml", &MANIFEST.replace("0.1.0", "9.0.0")), Some(Error::NeedsNewerApp));
    assert_eq!(with("plugin.toml", &MANIFEST.replace("\"test\"", "\"../a\"")), Some(Error::BadContent));
}

#[test]
fn unsafe_file_names_cannot_be_packed() {
    for name in ["../a.toml", "a.exe", "locales/../a.toml", "C:a.toml", "A.toml", ".toml"] {
        let files = Files::from([(name.to_owned(), Vec::new())]);
        assert_eq!(package::content(&files), None, "{name}");
    }
}
