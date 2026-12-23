use crate::{Outcome, app_data, safe_file};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::{fs, io};
use yncorkit_platform::network::ProxySettings;

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Backup {
    flags: u32,
    server: String,
    bypass: String,
    script: String,
}

impl From<ProxySettings> for Backup {
    fn from(settings: ProxySettings) -> Self {
        Self {
            flags: settings.flags,
            server: settings.server,
            bypass: settings.bypass,
            script: settings.script,
        }
    }
}

impl From<Backup> for ProxySettings {
    fn from(backup: Backup) -> Self {
        Self {
            flags: backup.flags,
            server: backup.server,
            bypass: backup.bypass,
            script: backup.script,
        }
    }
}

struct Proxy<R, A> {
    read: R,
    apply: A,
    backup: PathBuf,
}

pub fn turn_off() -> io::Result<Outcome> {
    windows_proxy()?.turn_off()
}

pub fn restore() -> io::Result<Outcome> {
    windows_proxy()?.restore()
}

pub fn has_backup() -> bool {
    backup_file().is_ok_and(|path| path.is_file())
}

fn windows_proxy()
-> io::Result<Proxy<impl Fn() -> io::Result<ProxySettings>, impl Fn(&ProxySettings) -> io::Result<()>>> {
    Ok(Proxy {
        read: || Ok(ProxySettings::read()?),
        apply: |settings: &ProxySettings| Ok(settings.apply()?),
        backup: backup_file()?,
    })
}

fn backup_file() -> io::Result<PathBuf> {
    Ok(app_data()?.join("proxy-backup.toml"))
}

impl<R, A> Proxy<R, A>
where
    R: Fn() -> io::Result<ProxySettings>,
    A: Fn(&ProxySettings) -> io::Result<()>,
{
    fn turn_off(&self) -> io::Result<Outcome> {
        let current = (self.read)()?;
        if !current.is_active() {
            return Ok(Outcome::NothingToDo);
        }
        let changed = current.turned_off();
        let content = toml::to_string(&Backup::from(current)).map_err(io::Error::other)?;
        safe_file::write(&self.backup, &content)?;
        (self.apply)(&changed)?;
        if (self.read)()?.is_active() {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        Ok(Outcome::Done)
    }

    fn restore(&self) -> io::Result<Outcome> {
        let content = fs::read_to_string(&self.backup)?;
        let backup: Backup = toml::from_str(&content).map_err(io::Error::other)?;
        (self.apply)(&backup.into())?;
        fs::remove_file(&self.backup)?;
        Ok(Outcome::Done)
    }
}

#[cfg(test)]
#[path = "proxy_tests.rs"]
mod tests;
