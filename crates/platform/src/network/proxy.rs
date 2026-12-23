use crate::Result;
use std::ptr::null_mut;
use windows::Win32::Foundation::{GlobalFree, HGLOBAL};
use windows::Win32::Networking::WinInet::{
    INTERNET_OPTION_PER_CONNECTION_OPTION, INTERNET_OPTION_REFRESH,
    INTERNET_OPTION_SETTINGS_CHANGED, INTERNET_PER_CONN, INTERNET_PER_CONN_AUTOCONFIG_URL,
    INTERNET_PER_CONN_FLAGS, INTERNET_PER_CONN_FLAGS_UI, INTERNET_PER_CONN_OPTION_LISTW,
    INTERNET_PER_CONN_OPTIONW, INTERNET_PER_CONN_OPTIONW_0, INTERNET_PER_CONN_PROXY_BYPASS,
    INTERNET_PER_CONN_PROXY_SERVER, InternetQueryOptionW, InternetSetOptionW, PROXY_TYPE_AUTO_PROXY_URL,
    PROXY_TYPE_PROXY,
};
use windows::core::{HSTRING, PWSTR};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProxySettings {
    pub flags: u32,
    pub server: String,
    pub bypass: String,
    pub script: String,
}

impl ProxySettings {
    pub fn read() -> Result<Self> {
        let mut options = [
            option(INTERNET_PER_CONN(INTERNET_PER_CONN_FLAGS_UI)),
            option(INTERNET_PER_CONN_PROXY_SERVER),
            option(INTERNET_PER_CONN_PROXY_BYPASS),
            option(INTERNET_PER_CONN_AUTOCONFIG_URL),
        ];
        let mut list = list(&mut options);
        let mut size = list.dwSize;
        unsafe {
            InternetQueryOptionW(
                None,
                INTERNET_OPTION_PER_CONNECTION_OPTION,
                Some((&raw mut list).cast()),
                &mut size,
            )
        }?;
        let [flags, server, bypass, script] = options;
        Ok(Self {
            flags: unsafe { flags.Value.dwValue },
            server: take_text(server),
            bypass: take_text(bypass),
            script: take_text(script),
        })
    }

    pub fn is_active(&self) -> bool {
        self.flags & (PROXY_TYPE_PROXY | PROXY_TYPE_AUTO_PROXY_URL) != 0
    }

    pub fn turned_off(&self) -> Self {
        Self {
            flags: self.flags & !(PROXY_TYPE_PROXY | PROXY_TYPE_AUTO_PROXY_URL),
            ..self.clone()
        }
    }

    pub fn apply(&self) -> Result<()> {
        let texts = [&self.server, &self.bypass, &self.script].map(HSTRING::from);
        let mut options = [
            option(INTERNET_PER_CONN_FLAGS),
            text_option(INTERNET_PER_CONN_PROXY_SERVER, &texts[0]),
            text_option(INTERNET_PER_CONN_PROXY_BYPASS, &texts[1]),
            text_option(INTERNET_PER_CONN_AUTOCONFIG_URL, &texts[2]),
        ];
        options[0].Value.dwValue = self.flags;
        let list = list(&mut options);
        unsafe {
            InternetSetOptionW(
                None,
                INTERNET_OPTION_PER_CONNECTION_OPTION,
                Some((&raw const list).cast()),
                list.dwSize,
            )?;
            InternetSetOptionW(None, INTERNET_OPTION_SETTINGS_CHANGED, None, 0)?;
            InternetSetOptionW(None, INTERNET_OPTION_REFRESH, None, 0)
        }
    }
}

fn option(name: INTERNET_PER_CONN) -> INTERNET_PER_CONN_OPTIONW {
    INTERNET_PER_CONN_OPTIONW {
        dwOption: name,
        ..Default::default()
    }
}

fn text_option(name: INTERNET_PER_CONN, text: &HSTRING) -> INTERNET_PER_CONN_OPTIONW {
    INTERNET_PER_CONN_OPTIONW {
        dwOption: name,
        Value: INTERNET_PER_CONN_OPTIONW_0 {
            pszValue: PWSTR(text.as_ptr().cast_mut()),
        },
    }
}

fn list(options: &mut [INTERNET_PER_CONN_OPTIONW]) -> INTERNET_PER_CONN_OPTION_LISTW {
    INTERNET_PER_CONN_OPTION_LISTW {
        dwSize: size_of::<INTERNET_PER_CONN_OPTION_LISTW>() as u32,
        pszConnection: PWSTR(null_mut()),
        dwOptionCount: options.len() as u32,
        dwOptionError: 0,
        pOptions: options.as_mut_ptr(),
    }
}

fn take_text(option: INTERNET_PER_CONN_OPTIONW) -> String {
    let text = unsafe { option.Value.pszValue };
    if text.is_null() {
        return String::new();
    }
    let content = unsafe { text.to_string() }.unwrap_or_default();
    let _ = unsafe { GlobalFree(Some(HGLOBAL(text.0.cast()))) };
    content
}
