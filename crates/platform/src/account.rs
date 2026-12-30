use crate::Result;
use windows::Win32::Foundation::{HLOCAL, LocalFree};
use windows::Win32::Security::Cryptography::{
    CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
};
use windows::core::PCWSTR;

pub fn lock(content: &[u8]) -> Result<Vec<u8>> {
    let mut result = CRYPT_INTEGER_BLOB::default();
    let flags = CRYPTPROTECT_UI_FORBIDDEN;
    let content = blob(content);
    unsafe { CryptProtectData(&content, PCWSTR::null(), None, None, None, flags, &mut result) }?;
    Ok(take(&result))
}

pub fn unlock(content: &[u8]) -> Result<Vec<u8>> {
    let mut result = CRYPT_INTEGER_BLOB::default();
    let flags = CRYPTPROTECT_UI_FORBIDDEN;
    unsafe { CryptUnprotectData(&blob(content), None, None, None, None, flags, &mut result) }?;
    Ok(take(&result))
}

fn blob(content: &[u8]) -> CRYPT_INTEGER_BLOB {
    CRYPT_INTEGER_BLOB { cbData: content.len() as u32, pbData: content.as_ptr().cast_mut() }
}

fn take(result: &CRYPT_INTEGER_BLOB) -> Vec<u8> {
    if result.pbData.is_null() {
        return Vec::new();
    }
    let content =
        unsafe { std::slice::from_raw_parts(result.pbData, result.cbData as usize) }.to_vec();
    unsafe { LocalFree(Some(HLOCAL(result.pbData.cast()))) };
    content
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_untouched_content_of_this_account_opens() {
        let locked = lock(b"content").unwrap_or_default();
        assert_eq!(unlock(&locked).ok().as_deref(), Some(&b"content"[..]));
        assert!(unlock(b"content").is_err());
        let mut changed = locked;
        if let Some(last) = changed.last_mut() {
            *last ^= 1;
        }
        assert!(unlock(&changed).is_err());
    }
}
