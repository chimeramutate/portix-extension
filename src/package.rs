//! An extension folder on disk, read and checked: what `portix-extension
//! check` reports and what Portix's Install dev extension accepts, by the
//! same code.
//!
//! Only the files the manifest names are read: `extension.toml`, each theme,
//! and `extension.wasm` when there is one. A link is refused, since it could
//! point anywhere on the computer.

use std::fs;
use std::path::Path;

use crate::manifest::{MANIFEST, Manifest, WASM};
use crate::theme::ThemeFile;

/// An extension's code is a small program; anything bigger is not one.
pub const MAX_WASM: u64 = 50 << 20;
pub const MAX_MANIFEST: u64 = 64 << 10;
pub const MAX_THEME: u64 = 256 << 10;
pub const MAX_ICON: u64 = 64 << 10;

/// A checked extension folder, held in memory: exactly the files an install writes.
pub struct Package {
    pub manifest: Manifest,
    files: Vec<(String, Vec<u8>)>,
}

impl Package {
    /// (path inside the extension, bytes), manifest first.
    pub fn files(&self) -> &[(String, Vec<u8>)] {
        &self.files
    }

    /// The bytes on disk once installed.
    pub fn size(&self) -> u64 {
        self.files.iter().map(|(_, b)| b.len() as u64).sum()
    }
}

/// Names the files, never their bytes.
impl std::fmt::Debug for Package {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Package").field("id", &self.manifest.id).field("files", &self.files.iter().map(|(p, _)| p).collect::<Vec<_>>()).finish()
    }
}

/// A regular file no bigger than `max`.
pub fn read_file(path: &Path, max: u64) -> Result<Vec<u8>, String> {
    let meta = fs::symlink_metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if !meta.is_file() {
        return Err(format!("{} is not a plain file.", path.display()));
    }
    if meta.len() > max {
        return Err(format!("{} is larger than {} KB.", path.display(), max >> 10));
    }
    fs::read(path).map_err(|e| e.to_string())
}

/// Checks an extension's files, by path inside it: the manifest, each theme
/// it names, and its code when it has some. Files it does not name are left out.
pub fn from_files(mut files: std::collections::BTreeMap<String, Vec<u8>>) -> Result<Package, String> {
    let toml = files.remove(MANIFEST).ok_or(format!("There is no {MANIFEST}, so it is not a Portix extension."))?;
    if toml.len() as u64 > MAX_MANIFEST {
        return Err(format!("{MANIFEST} is larger than {} KB.", MAX_MANIFEST >> 10));
    }
    let manifest = Manifest::parse(&String::from_utf8(toml.clone()).map_err(|_| format!("{MANIFEST} is not UTF-8 text."))?)?;
    let mut out = vec![(MANIFEST.to_owned(), toml)];
    for t in &manifest.terminal_themes {
        let bytes = files.remove(t).ok_or(format!("{t} is named in {MANIFEST} but missing."))?;
        if bytes.len() as u64 > MAX_THEME {
            return Err(format!("{t} is larger than {} KB.", MAX_THEME >> 10));
        }
        ThemeFile::parse(&bytes).map_err(|e| format!("{t}: {e}"))?;
        out.push((t.clone(), bytes));
    }
    for icon in manifest.views.iter().filter_map(|v| v.icon.as_ref()) {
        if out.iter().any(|(p, _)| p == icon) {
            continue;
        }
        let bytes = files.remove(icon).ok_or(format!("{icon} is named in {MANIFEST} but missing."))?;
        let head = String::from_utf8_lossy(&bytes[..bytes.len().min(200)]).trim_start().to_lowercase();
        if bytes.len() as u64 > MAX_ICON || !(head.starts_with("<svg") || head.starts_with("<?xml")) {
            return Err(format!("{icon} is not an SVG of at most {} KB.", MAX_ICON >> 10));
        }
        out.push((icon.clone(), bytes));
    }
    match files.remove(WASM) {
        Some(bytes) if bytes.len() as u64 > MAX_WASM => return Err(format!("{WASM} is larger than {} MB.", MAX_WASM >> 20)),
        Some(bytes) if !bytes.starts_with(b"\0asm") => return Err(format!("{WASM} is not a WebAssembly file.")),
        Some(bytes) => out.push((WASM.to_owned(), bytes)),
        None if manifest.has_code() => return Err(format!("It declares a view but has no {WASM}; build the extension first.")),
        None => {}
    }
    Ok(Package { manifest, files: out })
}

/// The paths an extension may contain: what `from_files` can use.
#[cfg(feature = "tools")]
fn wanted(path: &str) -> bool {
    path == MANIFEST || path == WASM || crate::manifest::file_ok(path, "themes", ".json") || crate::manifest::file_ok(path, "icons", ".svg")
}

/// Reads and checks an extension folder: its manifest, each theme it names,
/// and its code when it has some.
pub fn read_folder(dir: &Path) -> Result<Package, String> {
    if !fs::symlink_metadata(dir).is_ok_and(|m| m.is_dir()) {
        return Err(format!("{} is not a folder.", dir.display()));
    }
    let toml = read_file(&dir.join(MANIFEST), MAX_MANIFEST).map_err(|_| format!("{} has no {MANIFEST}, so it is not a Portix extension.", dir.display()))?;
    let manifest = Manifest::parse(&String::from_utf8(toml.clone()).map_err(|_| format!("{MANIFEST} is not UTF-8 text."))?)?;
    let mut files = std::collections::BTreeMap::from([(MANIFEST.to_owned(), toml)]);
    for t in &manifest.terminal_themes {
        files.insert(t.clone(), read_file(&dir.join(t), MAX_THEME)?);
    }
    for icon in manifest.views.iter().filter_map(|v| v.icon.as_ref()) {
        files.insert(icon.clone(), read_file(&dir.join(icon), MAX_ICON)?);
    }
    if fs::symlink_metadata(dir.join(WASM)).is_ok() {
        files.insert(WASM.to_owned(), read_file(&dir.join(WASM), MAX_WASM)?);
    }
    from_files(files)
}

/// The package as `.tar.gz`: what the registry serves and Portix installs.
#[cfg(feature = "tools")]
pub fn pack(p: &Package) -> Result<Vec<u8>, String> {
    let gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
    let mut tar = tar::Builder::new(gz);
    for (path, bytes) in &p.files {
        let mut h = tar::Header::new_gnu();
        h.set_size(bytes.len() as u64);
        h.set_mode(0o644);
        h.set_mtime(0);
        h.set_cksum();
        tar.append_data(&mut h, path, bytes.as_slice()).map_err(|e| e.to_string())?;
    }
    tar.into_inner().and_then(|gz| gz.finish()).map_err(|e| e.to_string())
}

/// Reads a downloaded `.tar.gz` in memory. Only plain files at the paths an
/// extension may have are taken; a link, a folder escape or an oversized
/// file fails the whole package, before anything touches the disk.
#[cfg(feature = "tools")]
pub fn unpack(archive: &[u8]) -> Result<Package, String> {
    use std::io::Read;
    let mut files = std::collections::BTreeMap::new();
    let mut total: u64 = 0;
    let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(archive));
    for entry in tar.entries().map_err(|e| format!("The package is damaged: {e}"))? {
        let mut entry = entry.map_err(|e| format!("The package is damaged: {e}"))?;
        let path = entry.path().map_err(|e| e.to_string())?.to_string_lossy().trim_start_matches("./").to_owned();
        let kind = entry.header().entry_type();
        if kind.is_dir() {
            continue;
        }
        if !kind.is_file() || !wanted(&path) {
            return Err(format!("The package has \"{path}\", which an extension may not contain."));
        }
        let size = entry.header().size().map_err(|e| e.to_string())?;
        total += size;
        if size > MAX_WASM || total > MAX_WASM + (1 << 20) {
            return Err("The package is larger than an extension may be.".into());
        }
        let mut bytes = Vec::with_capacity(size as usize);
        entry.by_ref().take(MAX_WASM + 1).read_to_end(&mut bytes).map_err(|e| format!("The package is damaged: {e}"))?;
        if files.insert(path.clone(), bytes).is_some() {
            return Err(format!("The package has {path} twice."));
        }
    }
    from_files(files)
}

/// The hex sha256 of `bytes`, as the registry lists it.
#[cfg(feature = "tools")]
pub fn sha256(bytes: &[u8]) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("portix-extension-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("themes")).unwrap();
        d
    }

    fn theme_json() -> String {
        let ansi: Vec<String> = (0..16).map(|_| "\"#112233\"".to_owned()).collect();
        format!(r##"{{"name":"Osaka","foreground":"#c0caf5","background":"#1a1b26","ansi":[{}]}}"##, ansi.join(","))
    }

    fn write(d: &Path, extra: &str) {
        fs::write(d.join(MANIFEST), format!("id = \"osaka\"\nname = \"Osaka\"\nversion = \"0.1.0\"\nschema_version = 1\nterminal_themes = [\"themes/osaka.json\"]\n{extra}")).unwrap();
        fs::write(d.join("themes/osaka.json"), theme_json()).unwrap();
    }

    #[test]
    fn reads_only_what_the_manifest_names() {
        let d = dir("ok");
        write(&d, "");
        fs::write(d.join("notes.txt"), "not named").unwrap();
        let p = read_folder(&d).unwrap();
        let names: Vec<&str> = p.files().iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, [MANIFEST, "themes/osaka.json"]);
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn refuses_links_missing_code_and_bad_themes() {
        let d = dir("refuse");
        write(&d, "");
        fs::remove_file(d.join("themes/osaka.json")).unwrap();
        std::os::unix::fs::symlink("/etc/hosts", d.join("themes/osaka.json")).unwrap();
        assert!(read_folder(&d).unwrap_err().contains("not a plain file"), "a link could point anywhere");
        fs::remove_file(d.join("themes/osaka.json")).unwrap();
        fs::write(d.join("themes/osaka.json"), "{}").unwrap();
        assert!(read_folder(&d).is_err());
        write(&d, "[views.main]\nlabel = \"Main\"\n");
        assert!(read_folder(&d).unwrap_err().contains("no extension.wasm"));
        fs::write(d.join(WASM), b"MZ not wasm").unwrap();
        assert!(read_folder(&d).unwrap_err().contains("not a WebAssembly"));
        assert!(read_folder(&d.join("nowhere")).is_err());
        fs::remove_dir_all(&d).unwrap();
    }

    #[cfg(feature = "tools")]
    #[test]
    fn packs_and_unpacks_the_same() {
        let p = read_folder(&Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/harbor-theme")).unwrap();
        let archive = pack(&p).unwrap();
        let back = unpack(&archive).unwrap();
        assert_eq!(back.files(), p.files());
        assert_eq!(pack(&back).unwrap(), archive, "the same files give the same archive, so the checksum is stable");
        assert_eq!(sha256(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    #[cfg(feature = "tools")]
    #[test]
    fn unpack_refuses_what_an_extension_cannot_hold() {
        let make = |path: &str, kind: tar::EntryType| {
            let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast()));
            let mut h = tar::Header::new_gnu();
            h.set_entry_type(kind);
            h.set_size(if kind == tar::EntryType::Symlink { 0 } else { 3 });
            h.set_mode(0o644);
            if kind == tar::EntryType::Symlink {
                h.set_link_name("/etc/passwd").unwrap();
            }
            // Written straight into the header: the tar crate refuses to make
            // a hostile path, but a downloaded archive can have one.
            let name = &mut h.as_gnu_mut().unwrap().name;
            name[..path.len()].copy_from_slice(path.as_bytes());
            h.set_cksum();
            tar.append(&h, if kind == tar::EntryType::Symlink { &b""[..] } else { &b"abc"[..] }).unwrap();
            tar.into_inner().unwrap().finish().unwrap()
        };
        assert!(unpack(&make("themes/x.json", tar::EntryType::Symlink)).unwrap_err().contains("may not contain"));
        assert!(unpack(&make("notes.txt", tar::EntryType::Regular)).unwrap_err().contains("may not contain"));
        assert!(unpack(&make("../extension.toml", tar::EntryType::Regular)).is_err());
        assert!(unpack(b"not a gzip").is_err());
    }

    #[test]
    fn the_shipped_example_is_valid() {
        let p = read_folder(&Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/harbor-theme")).unwrap();
        assert_eq!(p.manifest.id, "harbor-theme");
    }
}
