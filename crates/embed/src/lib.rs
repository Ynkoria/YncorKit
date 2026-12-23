mod texts;

pub use texts::embed_texts;

use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::{env, fs, io};

pub fn embed_plugins(folder: &str, output: &str) -> io::Result<()> {
    let root = env_path("CARGO_MANIFEST_DIR")?.join("../..").join(folder);
    println!("cargo:rerun-if-changed={}", root.display());
    let mut code = String::from("static BUILT_IN: &[&[(&str, &[u8])]] = &[\n");
    for plugin in sorted_paths(&root)? {
        code.push_str("    &[\n");
        for path in plugin_files(&plugin)? {
            let name = path.strip_prefix(&plugin).unwrap_or(&path).to_string_lossy();
            let name = name.replace('\\', "/");
            let _ = writeln!(code, "        ({name:?}, include_bytes!({path:?})),");
        }
        code.push_str("    ],\n");
    }
    code.push_str("];\n");
    write_code(output, &code)
}

pub fn write_code(output: &str, code: &str) -> io::Result<()> {
    fs::write(env_path("OUT_DIR")?.join(output), code)
}

pub fn plugin_files(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for path in sorted_paths(folder)? {
        if path.is_dir() {
            files.extend(sorted_paths(&path)?);
        } else {
            files.push(path);
        }
    }
    Ok(files)
}

fn sorted_paths(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let entries: io::Result<Vec<_>> = fs::read_dir(folder)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect();
    let mut paths = entries?;
    paths.sort();
    Ok(paths)
}

fn env_path(name: &str) -> io::Result<PathBuf> {
    env::var_os(name)
        .map(PathBuf::from)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, name.to_owned()))
}

pub fn toml_files(folder: &str) -> io::Result<Vec<(String, String)>> {
    let root = env_path("CARGO_MANIFEST_DIR")?.join("../..").join(folder);
    println!("cargo:rerun-if-changed={}", root.display());
    let mut files = Vec::new();
    for path in sorted_paths(&root)? {
        if path.extension().is_some_and(|extension| extension == "toml") {
            let name = path.file_stem().unwrap_or_default().to_string_lossy();
            files.push((name.into_owned(), fs::read_to_string(&path)?));
        }
    }
    Ok(files)
}
