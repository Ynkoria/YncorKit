use minisign::{KeyAlgorithm, KeyPair, PublicKey, SecretKey, SecretKeyBox};
use std::error::Error;
use std::io::Cursor;
use std::path::Path;
use std::{env, fs};
use yncorkit_database::Database;
use yncorkit_plugins::package::Files;
use yncorkit_plugins::{Plugin, package};

const USAGE: &str = "\
packer new-key <folder>
packer test-key <folder>
packer pack <plugin folder> <secret key> <output file>
packer problems <problem folder> <secret key> <output file>";

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<_> = env::args().skip(1).collect();
    let arguments: Vec<_> = arguments.iter().map(String::as_str).collect();
    match arguments.as_slice() {
        ["new-key", folder] => new_key(folder.as_ref(), true),
        ["test-key", folder] => new_key(folder.as_ref(), false),
        ["pack", folder, key, output] => pack(folder.as_ref(), key.as_ref(), output.as_ref()),
        ["problems", folder, key, output] => problems(folder.as_ref(), key.as_ref(), output.as_ref()),
        _ => Err(USAGE.into()),
    }
}

fn new_key(folder: &Path, protected: bool) -> Result<(), Box<dyn Error>> {
    let path = folder.join("yncorkit.key");
    if path.exists() {
        return Err("This folder already has a key.".into());
    }
    let (pair, secret) = if protected {
        let pair = KeyPair::generate_encrypted_keypair(KeyAlgorithm::Ed25519, None)?;
        let secret = pair.sk.to_box(None)?;
        (pair, secret)
    } else {
        let pair = KeyPair::generate_unencrypted_keypair(KeyAlgorithm::Ed25519)?;
        let secret = pair.sk.to_box(None)?;
        (pair, secret)
    };
    fs::write(path, secret.to_string())?;
    fs::write(folder.join("yncorkit.pub"), pair.pk.to_base64())?;
    println!("Public key: {}", pair.pk.to_base64());
    Ok(())
}

fn pack(folder: &Path, key: &Path, output: &Path) -> Result<(), Box<dyn Error>> {
    let mut files = Files::new();
    for path in yncorkit_embed::plugin_files(folder)? {
        let name = path.strip_prefix(folder)?.to_string_lossy().replace('\\', "/");
        files.insert(name, fs::read(path)?);
    }
    let content = package::content(&files).ok_or("The folder has a file that cannot be packed.")?;
    let plugin = Plugin::from_files(files, false).map_err(|error| error.name())?;
    let key = read_key(&fs::read_to_string(key)?)?;
    let signature = minisign::sign(None, &key, Cursor::new(&content), None, None)?;
    let data = package::join(&content, &signature.into_string()).ok_or("The package is too big.")?;
    fs::write(output, data)?;
    println!("{} {}", plugin.manifest.id, plugin.manifest.version);
    Ok(())
}

fn problems(folder: &Path, key: &Path, output: &Path) -> Result<(), Box<dyn Error>> {
    let database = yncorkit_database::build(yncorkit_embed::problems(folder)?)?;
    let key = read_key(&fs::read_to_string(key)?)?;
    let sign = |header: &[u8]| Some(minisign::sign(None, &key, Cursor::new(header), None, None).ok()?.into_string());
    let database = yncorkit_database::attach_signature(database, sign)?;
    let public_key = PublicKey::from_secret_key(&key)?.to_base64();
    let count = Database::open_signed(database.clone(), &[&public_key])?.problem_count();
    fs::write(output, database)?;
    println!("{count} problems");
    Ok(())
}

fn read_key(content: &str) -> Result<SecretKey, Box<dyn Error>> {
    let unprotected = SecretKeyBox::from_string(content)?.into_unencrypted_secret_key();
    unprotected.or_else(|_| Ok(SecretKeyBox::from_string(content)?.into_secret_key(None)?))
}
