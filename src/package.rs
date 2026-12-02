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

/// Reads and checks an extension folder: its manifest, each theme it names,
/// and its code when it has some.
pub fn read_folder(dir: &Path) -> Result<Package, String> {
    if !fs::symlink_metadata(dir).is_ok_and(|m| m.is_dir()) {
        return Err(format!("{} is not a folder.", dir.display()));
    }
    let toml = read_file(&dir.join(MANIFEST), MAX_MANIFEST).map_err(|_| format!("{} has no {MANIFEST}, so it is not a Portix extension.", dir.display()))?;
    let manifest = Manifest::parse(&String::from_utf8(toml.clone()).map_err(|_| format!("{MANIFEST} is not UTF-8 text."))?)?;
    let mut files = vec![(MANIFEST.to_owned(), toml)];
    for t in &manifest.terminal_themes {
        let bytes = read_file(&dir.join(t), MAX_THEME)?;
        ThemeFile::parse(&bytes).map_err(|e| format!("{t}: {e}"))?;
        files.push((t.clone(), bytes));
    }
    let wasm_path = dir.join(WASM);
    if fs::symlink_metadata(&wasm_path).is_ok() {
        let bytes = read_file(&wasm_path, MAX_WASM)?;
        if !bytes.starts_with(b"\0asm") {
            return Err(format!("{WASM} is not a WebAssembly file."));
        }
        files.push((WASM.to_owned(), bytes));
    } else if manifest.has_code() {
        return Err(format!("It declares a view but has no {WASM}; build the extension first."));
    }
    Ok(Package { manifest, files })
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

    #[test]
    fn the_shipped_example_is_valid() {
        let p = read_folder(&Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/harbor-theme")).unwrap();
        assert_eq!(p.manifest.id, "harbor-theme");
    }
}
