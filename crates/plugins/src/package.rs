use crate::Error;
use minisign_verify::{PublicKey, Signature};
use std::collections::BTreeMap;

pub const MAX_SIZE: usize = 1024 * 1024;
const MAX_FILES: usize = 32;
const MAX_NAME_LENGTH: usize = 40;
const MAGIC: &[u8] = b"YNKIT";
const VERSION: u8 = 1;

pub type Files = BTreeMap<String, Vec<u8>>;

pub fn content(files: &Files) -> Option<Vec<u8>> {
    let mut data = vec![VERSION, u8::try_from(files.len()).ok()?];
    for (name, file) in files {
        data.push(u8::try_from(name.len()).ok()?);
        data.extend(name.as_bytes());
        data.extend(u32::try_from(file.len()).ok()?.to_le_bytes());
        data.extend(file);
    }
    read_content(&data).is_ok().then_some(data)
}

pub fn join(content: &[u8], signature: &str) -> Option<Vec<u8>> {
    let length = u16::try_from(signature.len()).ok()?;
    let data = [MAGIC, &length.to_le_bytes(), signature.as_bytes(), content].concat();
    (data.len() <= MAX_SIZE).then_some(data)
}

pub fn read(data: &[u8], keys: &[&str]) -> Result<Files, Error> {
    if data.len() > MAX_SIZE {
        return Err(Error::NotAPackage);
    }
    let mut reader = Reader(data);
    if reader.take(MAGIC.len()) != Some(MAGIC) {
        return Err(Error::NotAPackage);
    }
    let length = reader.number::<2>().ok_or(Error::NotAPackage)?;
    let signature = reader.text(length).ok_or(Error::NotAPackage)?;
    let signature = Signature::decode(signature).map_err(|_| Error::BadSignature)?;
    if keys.is_empty() {
        return Err(Error::NoKey);
    }
    let signed = keys
        .iter()
        .filter_map(|key| PublicKey::from_base64(key).ok())
        .any(|key| key.verify(reader.0, &signature, false).is_ok());
    if !signed {
        return Err(Error::BadSignature);
    }
    read_content(reader.0)
}

pub fn read_unsigned(data: &[u8]) -> Result<Files, Error> {
    if data.len() > MAX_SIZE {
        return Err(Error::NotAPackage);
    }
    let content = data.strip_prefix(MAGIC).and_then(|data| data.strip_prefix(&[0, 0]));
    read_content(content.ok_or(Error::NotAPackage)?)
}

fn read_content(data: &[u8]) -> Result<Files, Error> {
    let mut reader = Reader(data);
    match reader.number::<1>() {
        Some(version) if version == usize::from(VERSION) => {}
        Some(_) => return Err(Error::NeedsNewerApp),
        None => return Err(Error::BadContent),
    }
    let count = reader.number::<1>().ok_or(Error::BadContent)?;
    let files = (0..count).map(|_| read_file(&mut reader)).collect::<Option<Files>>();
    files
        .filter(|files| files.len() == count && count <= MAX_FILES && reader.0.is_empty())
        .ok_or(Error::BadContent)
}

fn read_file(reader: &mut Reader) -> Option<(String, Vec<u8>)> {
    let length = reader.number::<1>()?;
    let name = reader.text(length).filter(|name| is_valid_name(name))?;
    let length = reader.number::<4>()?;
    Some((name.to_owned(), reader.take(length)?.to_owned()))
}

fn is_valid_name(name: &str) -> bool {
    let name = name.strip_prefix("locales/").unwrap_or(name);
    let known_type = name.strip_suffix(".toml").or_else(|| name.strip_suffix(".svg"));
    name.len() <= MAX_NAME_LENGTH
        && known_type.is_some_and(|name| {
            !name.is_empty() && name.bytes().all(|letter| letter.is_ascii_lowercase() || letter == b'_')
        })
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, length: usize) -> Option<&'a [u8]> {
        let (taken, rest) = self.0.split_at_checked(length)?;
        self.0 = rest;
        Some(taken)
    }

    fn number<const SIZE: usize>(&mut self) -> Option<usize> {
        let bytes = self.take(SIZE)?.iter().rev();
        Some(bytes.fold(0, |number, byte| number << 8 | usize::from(*byte)))
    }

    fn text(&mut self, length: usize) -> Option<&'a str> {
        std::str::from_utf8(self.take(length)?).ok()
    }
}
