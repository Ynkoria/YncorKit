use std::{env, io};

const LOADED_WHEN_USED: [&str; 4] = ["mf.dll", "mfplat.dll", "mfreadwrite.dll", "wscapi.dll"];
const ONLY_FROM_SYSTEM32: &str = "/DEPENDENTLOADFLAG:0x800";
const RESOURCE: &str = "../../assets/icons/icon.rc";

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed=../../assets/icons");
    for library in LOADED_WHEN_USED {
        println!("cargo:rustc-link-arg-bins=/DELAYLOAD:{library}");
    }
    println!("cargo:rustc-link-arg-bins=delayimp.lib");
    println!("cargo:rustc-link-arg-bins={ONLY_FROM_SYSTEM32}");
    let version = env::var("CARGO_PKG_VERSION").map_err(io::Error::other)?;
    let numbers = format!("VERSION_NUMBERS={},0", version.replace('.', ","));
    let text = format!("VERSION_TEXT=\"{version}\"");
    embed_resource::compile(RESOURCE, [numbers, text])
        .manifest_required()
        .map_err(io::Error::other)
}
