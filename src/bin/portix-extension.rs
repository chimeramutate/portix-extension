//! `portix-extension`: start an extension, and check it the way Portix will.
//!
//!     portix-extension new my-theme --name "My theme"
//!     portix-extension check my-theme

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use portix_extension::manifest::{MANIFEST, SCHEMA_VERSION, id_ok};
use portix_extension::package::read_folder;

const HELP: &str = "portix-extension: build extensions for Portix

Usage:
  portix-extension new <id> [--name \"Name\"]   Make a new extension folder <id>/
  portix-extension check [folder]             Check a folder the way Portix installs it (default: .)
  portix-extension package [folder] [--url <download url>]
                                              Make <id>-<version>.tar.gz for the Store and print
                                              its entry for extensions.json

An extension is a folder with extension.toml, files such as themes/*.json,
and extension.wasm for code. Install it in Portix with Extensions >
Install dev extension, choosing the folder.";

/// A neutral dark theme to edit, so a new extension installs as it is.
const STARTER_THEME: &str = r##"{
  "name": "NAME",
  "foreground": "#d0d7e2",
  "background": "#14181f",
  "ansi": ["#1c222b", "#e5707a", "#8cc98f", "#e6c07b", "#6fa8f2", "#c497d6", "#5fc4cf", "#c8d0db",
           "#4b5563", "#f08a93", "#a5dba8", "#f0d39b", "#93c0f8", "#d8b2e6", "#82d5de", "#ffffff"]
}
"##;

fn new(id: &str, name: &str) -> Result<PathBuf, String> {
    if !id_ok(id) {
        return Err(format!("\"{id}\" is not a valid extension id: a-z, 0-9 and -, 2 to 40 long."));
    }
    let dir = PathBuf::from(id);
    if dir.exists() {
        return Err(format!("{} already exists.", dir.display()));
    }
    std::fs::create_dir_all(dir.join("themes")).map_err(|e| e.to_string())?;
    let manifest = format!(
        "id = \"{id}\"\nname = {}\nversion = \"0.1.0\"\nschema_version = {SCHEMA_VERSION}\nauthors = []\ndescription = \"\"\nrepository = \"\"\n\n\
         # Terminal themes, each a JSON file in themes/; they join Portix's theme picker.\nterminal_themes = [\"themes/{id}.json\"]\n\n\
         # What the extension may do beyond its own files. Uncomment what it needs.\n\
         # [[capabilities]]\n# kind = \"storage\"\n#\n# [[capabilities]]\n# kind = \"network\"\n# origin = \"https://example.com\"\n",
        // TOML's own quoting, so any name stays one valid string.
        toml::Value::String(name.to_owned())
    );
    std::fs::write(dir.join(MANIFEST), manifest).map_err(|e| e.to_string())?;
    std::fs::write(dir.join(format!("themes/{id}.json")), STARTER_THEME.replace("\"NAME\"", &serde_json::Value::String(name.to_owned()).to_string())).map_err(|e| e.to_string())?;
    Ok(dir)
}

fn check(dir: &Path) -> Result<String, String> {
    let p = read_folder(dir)?;
    let m = &p.manifest;
    let mut out = vec![format!("ok  {} {}  ({})", m.id, m.version, m.name)];
    let themes = m.terminal_themes.len();
    if themes > 0 {
        out.push(format!("    adds {themes} terminal theme{}", if themes == 1 { "" } else { "s" }));
    }
    for v in &m.views {
        out.push(format!("    adds the view \"{}\" (runs in a later Portix)", v.label));
    }
    for c in &m.capabilities {
        out.push(format!("    may: {}", c.describe()));
    }
    out.push(format!("    {} files, {} KB", p.files().len(), p.size().div_ceil(1024)));
    Ok(out.join("\n"))
}

/// Writes the Store package next to the current folder and returns its index entry.
fn package(dir: &Path, url: Option<&str>) -> Result<String, String> {
    let p = read_folder(dir)?;
    let archive = portix_extension::package::pack(&p)?;
    let name = format!("{}-{}.tar.gz", p.manifest.id, p.manifest.version);
    std::fs::write(&name, &archive).map_err(|e| e.to_string())?;
    let url = url.map(String::from).unwrap_or_else(|| format!("https://github.com/OWNER/REPO/releases/download/v{}/{name}", p.manifest.version));
    let entry = portix_extension::registry::Entry::for_package(&p.manifest, url, portix_extension::package::sha256(&archive), archive.len() as u64);
    Ok(format!(
        "made {name} ({} KB)\nupload it as a release file, then add this to extensions.json:\n{}",
        archive.len().div_ceil(1024),
        serde_json::to_string_pretty(&entry).unwrap_or_default()
    ))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["new", id] => new(id, id).map(|d| format!("made {}/; edit it, then: portix-extension check {}", d.display(), d.display())),
        ["new", id, "--name", name] => new(id, name).map(|d| format!("made {}/; edit it, then: portix-extension check {}", d.display(), d.display())),
        ["check"] => check(Path::new(".")),
        ["check", dir] => check(Path::new(dir)),
        ["package"] => package(Path::new("."), None),
        ["package", dir] => package(Path::new(dir), None),
        ["package", dir, "--url", url] => package(Path::new(dir), Some(url)),
        [] | ["help"] | ["--help"] | ["-h"] => Ok(HELP.to_owned()),
        _ => Err(format!("Unknown command.\n\n{HELP}")),
    };
    match result {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
