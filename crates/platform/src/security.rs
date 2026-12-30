use crate::Result;
use windows::Win32::Foundation::{ERROR_SERVICE_NOT_ACTIVE, S_FALSE};
use windows::Win32::System::SecurityCenter::{
    WSC_SECURITY_PROVIDER, WSC_SECURITY_PROVIDER_ANTIVIRUS, WSC_SECURITY_PROVIDER_FIREWALL,
    WSC_SECURITY_PROVIDER_HEALTH, WSC_SECURITY_PROVIDER_HEALTH_POOR,
};
use windows::Win32::System::LibraryLoader::{LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
use windows::core::{Error, HRESULT, w};

#[link(name = "wscapi", kind = "raw-dylib")]
unsafe extern "system" {
    fn WscGetSecurityProviderHealth(providers: u32, health: *mut WSC_SECURITY_PROVIDER_HEALTH) -> HRESULT;
}

pub fn antivirus_is_weak() -> Result<bool> {
    is_weak(WSC_SECURITY_PROVIDER_ANTIVIRUS)
}

pub fn firewall_is_weak() -> Result<bool> {
    is_weak(WSC_SECURITY_PROVIDER_FIREWALL)
}

fn is_weak(provider: WSC_SECURITY_PROVIDER) -> Result<bool> {
    unsafe { LoadLibraryExW(w!("wscapi.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32) }?;
    let mut health = WSC_SECURITY_PROVIDER_HEALTH::default();
    let answer = unsafe { WscGetSecurityProviderHealth(provider.0 as u32, &mut health) };
    judge(answer, health)
}

fn judge(answer: HRESULT, health: WSC_SECURITY_PROVIDER_HEALTH) -> Result<bool> {
    if answer == S_FALSE {
        return Err(Error::from(ERROR_SERVICE_NOT_ACTIVE));
    }
    answer.ok()?;
    Ok(health == WSC_SECURITY_PROVIDER_HEALTH_POOR)
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::S_OK;
    use windows::Win32::System::SecurityCenter::WSC_SECURITY_PROVIDER_HEALTH_GOOD;

    #[test]
    fn a_sleeping_security_center_says_nothing() {
        assert!(judge(S_FALSE, WSC_SECURITY_PROVIDER_HEALTH_POOR).is_err());
        assert_eq!(judge(S_OK, WSC_SECURITY_PROVIDER_HEALTH_POOR), Ok(true));
        assert_eq!(judge(S_OK, WSC_SECURITY_PROVIDER_HEALTH_GOOD), Ok(false));
    }
}
