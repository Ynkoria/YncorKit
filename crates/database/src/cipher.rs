use crate::Error;
use windows::Win32::Foundation::NTSTATUS;
use windows::Win32::Security::Cryptography::*;

pub const TAG_SIZE: usize = 16;
pub const HASH_SIZE: usize = 32;
const NONCE_SIZE: usize = 12;
const APP_KEY: [u8; 32] = *b"YncorKit problem database key 01";

pub type Key = [u8; HASH_SIZE];

struct Session(BCRYPT_KEY_HANDLE);

impl Session {
    fn new(key: &Key) -> Result<Self, Error> {
        let mut handle = BCRYPT_KEY_HANDLE::default();
        let status = unsafe {
            BCryptGenerateSymmetricKey(BCRYPT_AES_GCM_ALG_HANDLE, &mut handle, None, key, 0)
        };
        check(status)?;
        Ok(Self(handle))
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = unsafe { BCryptDestroyKey(self.0) };
    }
}

pub fn file_key(salt: &[u8]) -> Result<Key, Error> {
    digest(BCRYPT_HMAC_SHA256_ALG_HANDLE, Some(&APP_KEY), salt)
}

pub fn hash(data: &[u8]) -> Result<[u8; HASH_SIZE], Error> {
    digest(BCRYPT_SHA256_ALG_HANDLE, None, data)
}

pub fn seal(key: &Key, number: u32, content: &[u8]) -> Result<Vec<u8>, Error> {
    let session = Session::new(key)?;
    let mut nonce = nonce(number);
    let mut tag = [0; TAG_SIZE];
    let mut output = vec![0; content.len()];
    let mut written = 0;
    let mode = mode(&mut nonce, &mut tag);
    let status = unsafe {
        let mode = Some(std::ptr::from_ref(&mode).cast());
        BCryptEncrypt(session.0, Some(content), mode, None, Some(&mut output), &mut written, BCRYPT_FLAGS(0))
    };
    check(status)?;
    output.extend(tag);
    Ok(output)
}

pub fn open(key: &Key, number: u32, sealed: &[u8]) -> Result<Vec<u8>, Error> {
    let (content, tag) = sealed.split_last_chunk::<TAG_SIZE>().ok_or(Error::Damaged)?;
    let session = Session::new(key)?;
    let mut nonce = nonce(number);
    let mut tag = *tag;
    let mut output = vec![0; content.len()];
    let mut written = 0;
    let mode = mode(&mut nonce, &mut tag);
    let status = unsafe {
        let mode = Some(std::ptr::from_ref(&mode).cast());
        BCryptDecrypt(session.0, Some(content), mode, None, Some(&mut output), &mut written, BCRYPT_FLAGS(0))
    };
    status.is_ok().then_some(output).ok_or(Error::Damaged)
}

fn digest(algorithm: BCRYPT_ALG_HANDLE, secret: Option<&[u8]>, data: &[u8]) -> Result<Key, Error> {
    let mut output = [0; HASH_SIZE];
    check(unsafe { BCryptHash(algorithm, secret, data, &mut output) })?;
    Ok(output)
}

fn mode(nonce: &mut [u8; NONCE_SIZE], tag: &mut [u8; TAG_SIZE]) -> BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO {
    BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO {
        cbSize: size_of::<BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO>() as u32,
        dwInfoVersion: BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO_VERSION,
        pbNonce: nonce.as_mut_ptr(),
        cbNonce: NONCE_SIZE as u32,
        pbTag: tag.as_mut_ptr(),
        cbTag: TAG_SIZE as u32,
        ..Default::default()
    }
}

fn nonce(number: u32) -> [u8; NONCE_SIZE] {
    let mut nonce = [0; NONCE_SIZE];
    nonce[..4].copy_from_slice(&number.to_le_bytes());
    nonce
}

fn check(status: NTSTATUS) -> Result<(), Error> {
    status.is_ok().then_some(()).ok_or(Error::Encryption)
}
