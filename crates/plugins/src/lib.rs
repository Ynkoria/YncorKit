mod error;
mod keys;
mod manifest;
pub mod package;
mod plugin;
mod store;

pub use error::Error;
pub use manifest::{Manifest, Version};
pub use plugin::Plugin;
pub use store::{EXTENSION, built_in, install, load_all, remove};
pub use yncorkit_cleanup as cleanup;

use keys::keys;
use std::fs::File;
use std::io::Read;
use std::path::Path;

pub fn open(path: &Path) -> Result<(Plugin, Vec<u8>), Error> {
    let mut content = Vec::new();
    File::open(path)
        .map_err(|_| Error::Unreadable)?
        .take(package::MAX_SIZE as u64 + 1)
        .read_to_end(&mut content)
        .map_err(|_| Error::Unreadable)?;
    let plugin = Plugin::from_package(&content, &keys())?;
    Ok((plugin, content))
}
