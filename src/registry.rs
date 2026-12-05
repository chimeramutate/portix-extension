//! The Store's list: `extensions.json` in the `portix-extensions` repository,
//! like Zed's extensions registry. Each entry says where a package is and
//! its sha256; Portix installs only a download whose checksum matches.
//!
//! ```json
//! { "schema_version": 1, "extensions": [ { "id": "kubernetes", "name": "Kubernetes",
//!   "version": "0.1.0", "description": "…", "authors": ["…"],
//!   "repository": "https://github.com/…", "download": "https://github.com/…/kubernetes-0.1.0.tar.gz",
//!   "sha256": "…64 hex…", "size": 131072 } ] }
//! ```

use serde::{Deserialize, Serialize};

use crate::manifest::{Manifest, id_ok};

/// Where Portix reads the Store from.
pub const INDEX_URL: &str = "https://raw.githubusercontent.com/chimeramutate/portix-extensions/main/extensions.json";
pub const SCHEMA_VERSION: u32 = 1;
/// The index is a list, not a catalog of files: anything bigger is wrong.
pub const MAX_INDEX: usize = 2 << 20;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub authors: Vec<String>,
    #[serde(default)]
    pub repository: String,
    /// The `.tar.gz` made by `portix-extension package`, over https.
    pub download: String,
    pub sha256: String,
    pub size: u64,
    /// What it brings, for the Store's tags: Themes, Views, Runs programs, Network.
    #[serde(default)]
    pub provides: Vec<String>,
    /// The oldest Portix this version works in, from its manifest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_portix: Option<String>,
}

/// The Store's tags for a manifest, from what it declares.
pub fn provides(m: &Manifest) -> Vec<String> {
    use crate::manifest::Capability;
    let mut tags = Vec::new();
    if !m.terminal_themes.is_empty() {
        tags.push("Themes".to_owned());
    }
    if !m.views.is_empty() {
        tags.push("Views".to_owned());
    }
    if m.capabilities.iter().any(|c| matches!(c, Capability::ProcessExec { .. })) {
        tags.push("Runs programs".to_owned());
    }
    if m.capabilities.iter().any(|c| matches!(c, Capability::Network(_))) {
        tags.push("Network".to_owned());
    }
    tags
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Index {
    schema_version: u32,
    extensions: Vec<serde_json::Value>,
}

impl Entry {
    /// The entry for a package, ready to paste into extensions.json.
    pub fn for_package(m: &Manifest, download: String, sha256: String, size: u64) -> Entry {
        Entry {
            id: m.id.clone(),
            name: m.name.clone(),
            version: m.version.clone(),
            description: m.description.clone(),
            authors: m.authors.clone(),
            repository: m.repository.clone(),
            download,
            sha256,
            size,
            provides: provides(m),
            min_portix: m.min_portix.clone(),
        }
    }

    /// Whether Portix `portix` can run this version.
    pub fn fits(&self, portix: &str) -> bool {
        crate::manifest::portix_fits(self.min_portix.as_deref(), portix)
    }

    fn check(&self) -> Result<(), String> {
        let hex = self.sha256.len() == 64 && self.sha256.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase());
        let url = self.download.starts_with("https://") && !self.download.contains(char::is_whitespace);
        if !id_ok(&self.id) || self.name.trim().is_empty() || !hex || !url || self.size == 0 || self.size > crate::package::MAX_WASM + (1 << 20) {
            return Err(format!("\"{}\" is not a valid entry", self.id));
        }
        Ok(())
    }
}

/// The Store's entries, by name. An entry that does not check out is left
/// out rather than trusted; a list in another layout fails as a whole.
pub fn parse(json: &str) -> Result<Vec<Entry>, String> {
    if json.len() > MAX_INDEX {
        return Err("The Store's list is too large.".into());
    }
    let index: Index = serde_json::from_str(json).map_err(|e| format!("The Store's list is not valid: {e}"))?;
    if index.schema_version != SCHEMA_VERSION {
        return Err(format!("The Store's list is version {}; this Portix reads {SCHEMA_VERSION}. Update Portix.", index.schema_version));
    }
    let mut out: Vec<Entry> = index.extensions.into_iter().filter_map(|v| serde_json::from_value::<Entry>(v).ok()).filter(|e| e.check().is_ok()).collect();
    out.sort_by_key(|e| e.name.to_lowercase());
    out.dedup_by(|a, b| a.id == b.id);
    Ok(out)
}

/// The whole index for `entries`, as the registry repository stores it.
pub fn render(entries: &[Entry]) -> String {
    serde_json::to_string_pretty(&serde_json::json!({ "schema_version": SCHEMA_VERSION, "extensions": entries })).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str) -> Entry {
        Entry {
            id: id.into(),
            name: id.into(),
            version: "0.1.0".into(),
            description: String::new(),
            authors: vec![],
            repository: String::new(),
            download: format!("https://example.com/{id}.tar.gz"),
            sha256: "a".repeat(64),
            size: 10,
            provides: vec!["Themes".into()],
            min_portix: None,
        }
    }

    #[test]
    fn reads_good_entries_and_drops_bad_ones() {
        let mut bad = entry("bad");
        bad.download = "http://insecure/bad.tar.gz".into();
        let mut short = entry("short");
        short.sha256 = "abc".into();
        let json = render(&[entry("kubernetes"), bad, short, entry("harbor-theme")]);
        let got = parse(&json).unwrap();
        assert_eq!(got.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), ["harbor-theme", "kubernetes"]);
        assert!(parse(r#"{"schema_version":2,"extensions":[]}"#).unwrap_err().contains("Update Portix"));
        assert!(parse("[]").is_err());
    }

    #[test]
    fn an_entry_says_which_portix_it_needs() {
        let mut k = entry("kubernetes");
        assert!(k.fits("0.0.1"));
        k.min_portix = Some("0.1.2".into());
        let back = parse(&render(&[k])).unwrap();
        assert_eq!(back[0].min_portix.as_deref(), Some("0.1.2"), "kept through the list");
        assert!(back[0].fits("0.1.2") && !back[0].fits("0.1.1"));
    }
}
