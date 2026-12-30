use crate::Error;
use crate::bytes::{number, part};
use crate::cipher::{self, HASH_SIZE, Key, TAG_SIZE};
use minisign_verify::{PublicKey, Signature};
use std::borrow::Cow;

const MAGIC: &[u8; 8] = b"YNCORKIT";
const VERSION: u32 = 2;
const SALT_SIZE: usize = 12;
const HASH_OFFSET: usize = 20 + SALT_SIZE;
const HEADER_SIZE: usize = HASH_OFFSET + HASH_SIZE;
const ENTRY_SIZE: usize = 8 + HASH_SIZE;
const TABLE_NUMBER: u32 = u32::MAX;

#[derive(Default)]
pub struct Container {
    data: Cow<'static, [u8]>,
    key: Key,
    table: Vec<u8>,
    signed: bool,
}

impl Container {
    pub fn open(data: &'static [u8]) -> Result<Self, Error> {
        Self::read(Cow::Borrowed(data), false)
    }

    pub fn open_signed(data: Vec<u8>, keys: &[&str]) -> Result<Self, Error> {
        check_format(&data)?;
        let signature = data.get(end(&data)?..).and_then(|text| std::str::from_utf8(text).ok());
        let signature = signature.and_then(|text| Signature::decode(text).ok()).ok_or(Error::BadSignature)?;
        let header = part(&data, 0, HEADER_SIZE).ok_or(Error::NotADatabase)?;
        let mut keys = keys.iter().filter_map(|key| PublicKey::from_base64(key).ok());
        if !keys.any(|key| key.verify(header, &signature, false).is_ok()) {
            return Err(Error::BadSignature);
        }
        Self::read(Cow::Owned(data), true)
    }

    fn read(data: Cow<'static, [u8]>, signed: bool) -> Result<Self, Error> {
        check_format(&data)?;
        let key = cipher::file_key(part(&data, 20, SALT_SIZE).ok_or(Error::Damaged)?)?;
        let count = number(&data, 12).ok_or(Error::Damaged)? as usize;
        let sealed = part(&data, HEADER_SIZE, table_size(count).ok_or(Error::Damaged)?);
        let sealed = sealed.ok_or(Error::Damaged)?;
        if signed && part(&data, HASH_OFFSET, HASH_SIZE) != Some(&cipher::hash(sealed)?) {
            return Err(Error::Damaged);
        }
        let table = cipher::open(&key, TABLE_NUMBER, sealed)?;
        Ok(Self { data, key, table, signed })
    }

    pub fn blob(&self, position: u32) -> Result<Vec<u8>, Error> {
        let entry = position as usize * ENTRY_SIZE;
        let entry = part(&self.table, entry, ENTRY_SIZE).ok_or(Error::Damaged)?;
        let place = number(entry, 0).zip(number(entry, 4)).ok_or(Error::Damaged)?;
        let sealed = part(&self.data, place.0 as usize, place.1 as usize).ok_or(Error::Damaged)?;
        if self.signed && entry[8..] != cipher::hash(sealed)? {
            return Err(Error::Damaged);
        }
        cipher::open(&self.key, position, sealed)
    }
}

pub fn write(blobs: Vec<Vec<u8>>) -> Result<Vec<u8>, Error> {
    let hashes = blobs.iter().map(|blob| cipher::hash(blob)).collect::<Result<Vec<_>, _>>()?;
    let salt = &cipher::hash(&hashes.concat())?[..SALT_SIZE];
    let key = cipher::file_key(salt)?;
    let too_big = || Error::Problem("The database is too big.".to_owned());
    let count = u32::try_from(blobs.len()).map_err(|_| too_big())?;
    let start = table_size(blobs.len()).ok_or_else(too_big)? + HEADER_SIZE;
    let mut table = Vec::new();
    let mut content = Vec::new();
    for (position, blob) in (0..count).zip(&blobs) {
        let sealed = cipher::seal(&key, position, blob)?;
        let offset = u32::try_from(start + content.len()).map_err(|_| too_big())?;
        let length = u32::try_from(sealed.len()).map_err(|_| too_big())?;
        table.extend(offset.to_le_bytes());
        table.extend(length.to_le_bytes());
        table.extend(cipher::hash(&sealed)?);
        content.extend(sealed);
    }
    let table = cipher::seal(&key, TABLE_NUMBER, &table)?;
    let end = u32::try_from(start + content.len()).map_err(|_| too_big())?;
    let numbers = [VERSION, count, end].map(u32::to_le_bytes).concat();
    Ok([MAGIC.as_slice(), &numbers, salt, &cipher::hash(&table)?, &table, &content].concat())
}

pub fn attach_signature(
    mut database: Vec<u8>,
    sign: impl FnOnce(&[u8]) -> Option<String>,
) -> Result<Vec<u8>, Error> {
    check_format(&database)?;
    database.truncate(end(&database)?);
    let header = part(&database, 0, HEADER_SIZE).ok_or(Error::NotADatabase)?;
    let signature = sign(header).ok_or(Error::BadSignature)?;
    database.extend(signature.into_bytes());
    Ok(database)
}

fn check_format(data: &[u8]) -> Result<(), Error> {
    if part(data, 0, MAGIC.len()) != Some(MAGIC) {
        return Err(Error::NotADatabase);
    }
    match number(data, 8) {
        Some(VERSION) => Ok(()),
        Some(_) => Err(Error::NeedsNewerApp),
        None => Err(Error::NotADatabase),
    }
}

fn end(data: &[u8]) -> Result<usize, Error> {
    number(data, 16).map(|end| end as usize).ok_or(Error::NotADatabase)
}

fn table_size(count: usize) -> Option<usize> {
    count.checked_mul(ENTRY_SIZE)?.checked_add(TAG_SIZE)
}
