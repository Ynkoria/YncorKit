use std::{env, io};

const RESOURCE: &str = "../../assets/icons/icon.rc";

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed=../../assets/icons");
    let version = env::var("CARGO_PKG_VERSION").map_err(io::Error::other)?;
    let numbers = format!("VERSION_NUMBERS={},0", version.replace('.', ","));
    let text = format!("VERSION_TEXT=\"{version}\"");
    embed_resource::compile(RESOURCE, [numbers, text])
        .manifest_optional()
        .map_err(io::Error::other)
}
