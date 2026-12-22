//! An extension's manifest, `extension.toml`, in the style of Zed: who it is,
//! what it adds to Portix (its contributions) and what it may do (its
//! capabilities). Contributions that need no code, like terminal themes, are
//! files the manifest points at; anything that runs is `extension.wasm`.
//!
//! The folder comes from anyone, so everything is checked here. An unknown
//! key, contribution or capability fails the install instead of being
//! ignored: an extension written for a newer Portix must not get more than
//! this one can show the user.

use std::collections::BTreeMap;

use serde::Deserialize;

pub const MANIFEST: &str = "extension.toml";
pub const WASM: &str = "extension.wasm";
/// The manifest layout this Portix reads, like Zed's `schema_version`.
pub const SCHEMA_VERSION: u32 = 1;

/// What an extension may do beyond drawing its own view. Nothing reaches SSH
/// profiles, terminals or their secrets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Capability {
    /// Keep its own settings on this computer.
    Storage,
    /// HTTP requests to one origin, like `https://kibana.example.com`.
    Network(String),
    /// Run one program on this computer, as Zed's `process:exec`: `command`
    /// is a program name found on PATH, never a path or a shell; `args` is
    /// the pattern its arguments must match (`*` one argument, `?` one safe
    /// argument, `**` the rest).
    ProcessExec { command: String, args: Vec<String> },
    /// Run one program on the SSH profiles the user allows the extension to
    /// use, over Portix's own SSH, with the same patterns as `process:exec`.
    /// Portix quotes every argument for the server's shell.
    SshExec { command: String, args: Vec<String> },
}

impl Capability {
    /// How the install screen says it.
    pub fn describe(&self) -> String {
        match self {
            Capability::Storage => "Keep its own settings and files on this computer".into(),
            Capability::Network(origin) if origin == ANY_ORIGIN => "Connect to any web address you send a request to".into(),
            Capability::Network(origin) => format!("Connect to {origin}"),
            Capability::ProcessExec { command, args } => format!("Run `{}` on this computer", std::iter::once(command.as_str()).chain(args.iter().map(String::as_str)).collect::<Vec<_>>().join(" ")),
            Capability::SshExec { command, args } => format!("Run `{}` on SSH servers you allow", std::iter::once(command.as_str()).chain(args.iter().map(String::as_str)).collect::<Vec<_>>().join(" ")),
        }
    }

    /// Whether running `command` with `args` on this computer is what this capability grants.
    pub fn allows(&self, command: &str, args: &[String]) -> bool {
        matches!(self, Capability::ProcessExec { command: c, args: p } if c == command && matches_pattern(p, args))
    }

    /// Whether running `command` with `args` on a server is what this capability grants.
    pub fn allows_ssh(&self, command: &str, args: &[String]) -> bool {
        matches!(self, Capability::SshExec { command: c, args: p } if c == command && matches_pattern(p, args))
    }
}

/// One argument: itself, or one of `a|b|c` exactly.
fn matches_word(p: &str, a: &str) -> bool {
    if p.contains('|') { p.split('|').any(|alt| !alt.is_empty() && alt == a) } else { p == a }
}

/// `*` one argument that is not an option, `?` one safe argument, `**` the
/// rest, `a|b` one of those, anything else itself. `*` never matches a word
/// starting with `-`: where it stands for a name, an option there (`--all`,
/// `--as=admin`) would grant more than the capability says.
fn matches_pattern(pattern: &[String], args: &[String]) -> bool {
    let mut i = 0;
    for (n, p) in pattern.iter().enumerate() {
        if p == "**" && n + 1 == pattern.len() {
            return true;
        }
        match args.get(i) {
            Some(a) if (p == "*" && !a.starts_with('-')) || matches_word(p, a) || (p == "?" && safe_arg(a)) => i += 1,
            _ => return false,
        }
    }
    i == args.len()
}

/// What `?` matches: one plain word that no shell reads specially and no
/// program takes as an option. For a command that hands its arguments to a
/// shell, as `ssh host -- kubectl …` does on the server, so a name from
/// outside cannot add a command there.
pub fn safe_arg(a: &str) -> bool {
    !a.is_empty() && a.len() <= 253 && !a.starts_with('-') && a.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | '_' | ':' | '@' | '/' | '='))
}

/// A program name a capability may name: letters, digits, `-`, `_`, `.`;
/// no path, so PATH decides which program it is, as for the user's shell.
fn command_ok(c: &str) -> bool {
    !c.is_empty() && c.len() <= 64 && c.chars().all(|x| x.is_ascii_alphanumeric() || matches!(x, '-' | '_' | '.')) && !c.starts_with(['.', '-'])
}

/// Whether some capability in `caps` lets the extension run this.
pub fn may_run(caps: &[Capability], command: &str, args: &[String]) -> bool {
    caps.iter().any(|c| c.allows(command, args))
}

/// Whether some capability in `caps` lets the extension run this on a server.
pub fn may_run_ssh(caps: &[Capability], command: &str, args: &[String]) -> bool {
    caps.iter().any(|c| c.allows_ssh(command, args))
}

/// `https://host[:port]`, or plain http for this computer only. No path, no
/// wildcard: a capability names exactly one place.
/// A `network` origin that allows every http(s) address, for an HTTP client.
pub const ANY_ORIGIN: &str = "*";

/// Whether a `network` capability lets a request go to `url`: its origin is
/// the url's scheme, host and port, or it is [`ANY_ORIGIN`].
pub fn may_connect(capabilities: &[Capability], url: &str) -> bool {
    let Some((scheme, rest)) = url.split_once("://") else { return false };
    // A WebSocket, or a TCP connection, goes where its http or https origin may; TLS counts as https.
    let scheme = match scheme.to_ascii_lowercase().as_str() {
        "ws" | "http" | "tcp" => "http",
        "wss" | "https" | "tls" => "https",
        _ => return false,
    };
    let origin = format!("{scheme}://{}", rest.split(['/', '?', '#']).next().unwrap_or_default());
    true
        && capabilities.iter().any(|c| matches!(c, Capability::Network(o) if o == ANY_ORIGIN || o.eq_ignore_ascii_case(&origin)))
}

fn origin_ok(o: &str) -> Result<&str, String> {
    let bad = || Err(format!("\"{o}\" is not an origin like https://example.com"));
    let Some((scheme, rest)) = o.split_once("://") else { return bad() };
    let host = rest.rsplit_once(':').map_or(rest, |(h, port)| if port.parse::<u16>().is_ok() { h } else { rest });
    let local = matches!(host, "localhost" | "127.0.0.1" | "[::1]");
    let host_ok = !host.is_empty()
        && host.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '[' | ']' | ':'))
        && !host.starts_with(['.', '-']);
    if !host_ok || rest.contains(['/', '?', '#', '*', '@']) || !(scheme == "https" || (scheme == "http" && local)) {
        return bad();
    }
    Ok(o)
}

/// A screen of its own, with a rail entry. It runs `extension.wasm`.
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub id: String,
    pub label: String,
    /// Its rail icon, `icons/name.svg` in the extension. With `currentColor`
    /// it takes the rail's colors; otherwise its own.
    pub icon: Option<String>,
    /// Draws the view's built-in nodes (buttons, inputs, tabs, trees) at the
    /// smaller sizes. Off, they keep their usual size.
    pub compact: bool,
    /// Shows the Console bar along the view's foot, with what the extension
    /// logged and how its calls failed (Portix 0.1.18 and later). Off, there
    /// is none.
    pub console: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Manifest {
    /// Names its folder and keys its settings; never changes.
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub authors: Vec<String>,
    pub repository: String,
    /// Paths inside the extension's folder, each a theme file.
    pub terminal_themes: Vec<String>,
    pub views: Vec<View>,
    pub capabilities: Vec<Capability>,
    /// The oldest Portix it works in, like `0.1.2`: one that draws every
    /// part of the view it sends. None: any Portix that reads this manifest.
    pub min_portix: Option<String>,
}

/// A version's numbers, its `-beta.1` style suffix left out.
fn numbers(v: &str) -> Vec<u64> {
    v.split_once('-').map_or(v, |(c, _)| c).split('.').map(|n| n.parse().unwrap_or(0)).collect()
}

/// Whether Portix `portix` is new enough for an extension needing `min_portix`.
pub fn portix_fits(min_portix: Option<&str>, portix: &str) -> bool {
    min_portix.is_none_or(|min| numbers(portix) >= numbers(min))
}

impl Manifest {
    /// Whether the Portix running, version `portix`, is new enough for it.
    pub fn fits(&self, portix: &str) -> Result<(), String> {
        match &self.min_portix {
            Some(min) if !portix_fits(Some(min), portix) => Err(format!("{} needs Portix {min} or later; this is Portix {portix}. Update Portix first.", self.name)),
            _ => Ok(()),
        }
    }

    /// Whether it has code to run, and so needs `extension.wasm`.
    pub fn has_code(&self) -> bool {
        !self.views.is_empty()
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawView {
    label: String,
    icon: Option<String>,
    #[serde(default)]
    compact: bool,
    #[serde(default)]
    console: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCapability {
    kind: String,
    origin: Option<String>,
    command: Option<String>,
    args: Option<Vec<String>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    id: String,
    name: String,
    version: String,
    schema_version: u32,
    #[serde(default)]
    description: String,
    #[serde(default)]
    authors: Vec<String>,
    #[serde(default)]
    repository: String,
    #[serde(default)]
    terminal_themes: Vec<String>,
    #[serde(default)]
    views: BTreeMap<String, RawView>,
    #[serde(default)]
    capabilities: Vec<RawCapability>,
    min_portix: Option<String>,
}

/// Lowercase letters, digits and dashes, 2 to 40 long, not starting or ending with a dash.
pub fn id_ok(id: &str) -> bool {
    (2..=40).contains(&id.len())
        && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !id.starts_with('-')
        && !id.ends_with('-')
}

/// `1.2.3`, with an optional `-beta.1` style suffix.
fn version_ok(v: &str) -> bool {
    let core = v.split_once('-').map_or(v, |(c, _)| c);
    let parts: Vec<&str> = core.split('.').collect();
    parts.len() == 3 && parts.iter().all(|p| !p.is_empty() && p.len() <= 6 && p.chars().all(|c| c.is_ascii_digit())) && v.len() <= 40
}

/// A file path inside the extension's folder: relative, forward slashes, no
/// `..`, and only the folders and types Portix copies.
pub fn file_ok(path: &str, folder: &str, ext: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    parts.len() == 2
        && parts[0] == folder
        && parts[1].len() <= 80
        && parts[1].ends_with(ext)
        && parts[1].len() > ext.len()
        && parts[1].chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        && !parts[1].starts_with('.')
}

fn clean(s: &str, max: usize) -> String {
    s.chars().filter(|c| !c.is_control()).take(max).collect::<String>().trim().to_owned()
}

impl Manifest {
    pub fn parse(text: &str) -> Result<Manifest, String> {
        let raw: Raw = toml::from_str(text).map_err(|e| {
            let msg = e.message().to_owned();
            if msg.contains("unknown field") {
                format!("{msg}. This extension needs a newer Portix.")
            } else {
                format!("extension.toml is not valid: {msg}")
            }
        })?;
        if raw.schema_version != SCHEMA_VERSION {
            return Err(format!("It is written for manifest version {}; this Portix reads version {SCHEMA_VERSION}.", raw.schema_version));
        }
        if !id_ok(&raw.id) {
            return Err(format!("\"{}\" is not a valid extension id (a-z, 0-9 and -, 2 to 40 long).", raw.id));
        }
        if !version_ok(&raw.version) {
            return Err(format!("\"{}\" is not a version like 1.2.3.", raw.version));
        }
        if let Some(v) = raw.min_portix.as_deref().filter(|v| !version_ok(v)) {
            return Err(format!("min_portix \"{v}\" is not a version like 1.2.3."));
        }
        let name = clean(&raw.name, 60);
        if name.is_empty() {
            return Err("The extension has no name.".into());
        }
        for t in &raw.terminal_themes {
            if !file_ok(t, "themes", ".json") {
                return Err(format!("\"{t}\" is not a theme file like themes/name.json."));
            }
        }
        let mut views = Vec::new();
        for (id, v) in raw.views {
            if !id_ok(&id) {
                return Err(format!("\"{id}\" is not a valid view id."));
            }
            let label = clean(&v.label, 30);
            if label.is_empty() {
                return Err(format!("View \"{id}\" has no label."));
            }
            if let Some(icon) = &v.icon {
                if !file_ok(icon, "icons", ".svg") {
                    return Err(format!("\"{icon}\" is not an icon file like icons/name.svg."));
                }
            }
            views.push(View { id, label, icon: v.icon, compact: v.compact, console: v.console });
        }
        let mut capabilities = Vec::new();
        for c in raw.capabilities {
            let cap = match (c.kind.as_str(), c.origin, c.command, c.args) {
                ("storage", None, None, None) => Capability::Storage,
                ("network", Some(o), None, None) if o.trim() == ANY_ORIGIN => Capability::Network(ANY_ORIGIN.into()),
                ("network", Some(o), None, None) => Capability::Network(origin_ok(o.trim())?.to_owned()),
                ("network", None, ..) => return Err("A network capability needs an origin.".into()),
                (kind @ ("process:exec" | "ssh:exec"), None, Some(command), Some(args)) => {
                    if !command_ok(&command) {
                        return Err(format!("\"{command}\" is not a program name; a capability names a program, never a path."));
                    }
                    if args.len() > 32 || args.iter().any(|a| a.is_empty() || a.len() > 200 || a.chars().any(char::is_control)) {
                        return Err(format!("The arguments allowed for {command} are not valid."));
                    }
                    if args.iter().take(args.len().saturating_sub(1)).any(|a| a == "**") {
                        return Err("\"**\" may only be the last argument.".into());
                    }
                    if kind == "ssh:exec" { Capability::SshExec { command, args } } else { Capability::ProcessExec { command, args } }
                }
                (kind @ ("process:exec" | "ssh:exec"), ..) => return Err(format!("A {kind} capability needs a command and args.")),
                (kind @ ("storage" | "network"), ..) => return Err(format!("The {kind} capability has a field it does not take.")),
                (kind, ..) => return Err(format!("Unknown capability \"{kind}\"; this Portix cannot grant it.")),
            };
            if !capabilities.contains(&cap) {
                capabilities.push(cap);
            }
        }
        Ok(Manifest {
            id: raw.id,
            name,
            version: raw.version,
            description: clean(&raw.description, 500),
            authors: raw.authors.iter().map(|a| clean(a, 80)).filter(|a| !a.is_empty()).take(10).collect(),
            repository: clean(&raw.repository, 200),
            terminal_themes: raw.terminal_themes,
            views,
            capabilities,
            min_portix: raw.min_portix,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn min_portix_turns_away_an_older_portix() {
        let m = |extra: &str| Manifest::parse(&format!("id = \"ok\"\nname = \"Kube\"\nversion = \"1.0.0\"\nschema_version = 1\n{extra}"));
        let any = m("").unwrap();
        assert!(any.fits("0.0.1").is_ok(), "no minimum: any Portix");
        let k = m("min_portix = \"0.1.10\"").unwrap();
        assert!(k.fits("0.1.10").is_ok() && k.fits("0.2.0").is_ok() && k.fits("0.1.10-beta.1").is_ok());
        assert!(k.fits("0.1.9").unwrap_err().contains("needs Portix 0.1.10 or later; this is Portix 0.1.9"), "numbers, not text: 0.1.9 is older than 0.1.10");
        assert!(m("min_portix = \"latest\"").unwrap_err().contains("not a version"));
    }

    #[test]
    fn exec_patterns_match_like_zed() {
        let cap = Capability::ProcessExec { command: "kubectl".into(), args: vec!["get".into(), "*".into(), "-o".into(), "json".into()] };
        let a = |s: &str| s.split(' ').map(String::from).collect::<Vec<_>>();
        assert!(cap.allows("kubectl", &a("get pods -o json")));
        assert!(!cap.allows("kubectl", &a("delete pods -o json")));
        assert!(!cap.allows("kubectl", &a("get pods -o json --extra")));
        assert!(!cap.allows("kubectl", &a("get pods")));
        assert!(!cap.allows("helm", &a("get pods -o json")));
        // `*` is a name, never an option that widens what runs.
        let restart = Capability::ProcessExec { command: "kubectl".into(), args: vec!["rollout".into(), "restart".into(), "deployment".into(), "*".into()] };
        assert!(restart.allows("kubectl", &a("rollout restart deployment shop")));
        assert!(!restart.allows("kubectl", &a("rollout restart deployment --all")));
        assert!(!cap.allows("kubectl", &a("get --as=system:admin -o json")));
        let rest = Capability::ProcessExec { command: "kubectl".into(), args: vec!["logs".into(), "**".into()] };
        assert!(rest.allows("kubectl", &a("logs web -n default --tail 500")));
        assert!(!rest.allows("kubectl", &a("exec web -- sh")));
        let ssh = Capability::SshExec { command: "kubectl".into(), args: vec!["get".into(), "*".into()] };
        assert!(ssh.allows_ssh("kubectl", &a("get pods")) && !ssh.allows("kubectl", &a("get pods")), "ssh:exec is only for servers");
        assert!(!cap.allows_ssh("kubectl", &a("get pods -o json")), "process:exec is only for this computer");
        assert!(!may_run(&[Capability::Storage], "kubectl", &a("get pods")));
        let one_of = Capability::ProcessExec { command: "kubectl".into(), args: vec!["get".into(), "pods|deployments".into(), "-o".into(), "json".into()] };
        assert!(one_of.allows("kubectl", &a("get pods -o json")) && one_of.allows("kubectl", &a("get deployments -o json")));
        assert!(!one_of.allows("kubectl", &a("get secrets -o json")) && !one_of.allows("kubectl", &a("get pods|deployments -o json")) && !one_of.allows("kubectl", &a("get pods|secrets -o json")));
        let empty = Capability::ProcessExec { command: "kubectl".into(), args: vec!["get".into(), "pods|".into()] };
        assert!(!empty.allows("kubectl", &["get".into(), String::new()]), "an empty alternative matches nothing");
    }

    #[test]
    fn question_mark_takes_only_safe_words() {
        let cap = Capability::ProcessExec { command: "ssh".into(), args: vec!["?".into(), "--".into(), "kubectl".into(), "--context".into(), "?".into(), "get".into(), "pods".into()] };
        let ok = |host: &str, ctx: &str| cap.allows("ssh", &[host.into(), "--".into(), "kubectl".into(), "--context".into(), ctx.into(), "get".into(), "pods".into()]);
        assert!(ok("deploy@web-1.example.com", "kind-rancher-cluster"));
        assert!(ok("myserver", "arn:aws:eks:eu-west-1:123:cluster/prod"));
        assert!(!ok("-oProxyCommand=sh", "prod"), "an option in place of the host");
        assert!(!ok("web", "prod; rm -rf ~"), "a second command on the server");
        assert!(!ok("web", "$(id)"));
        assert!(!ok("web", "a b"));
        assert!(!ok("web", ""));
    }

    const OK: &str = r#"
        id = "kibana-logs"
        name = "Kibana logs"
        version = "0.1.0"
        schema_version = 1
        authors = ["Jane <jane@example.com>"]
        description = "Search logs."
        terminal_themes = ["themes/osaka.json"]

        [views.logs]
        label = "Logs"

        [[capabilities]]
        kind = "storage"

        [[capabilities]]
        kind = "network"
        origin = "https://kibana.example.com"

        [[capabilities]]
        kind = "storage"
    "#;

    #[test]
    fn any_origin_reaches_every_address_and_one_origin_only_its_own() {
        let any = Manifest::parse("id = \"ok\"\nname = \"n\"\nversion = \"1.0.0\"\nschema_version = 1\n[[capabilities]]\nkind = \"network\"\norigin = \"*\"").unwrap();
        assert!(may_connect(&any.capabilities, "http://10.0.0.5:8080/api?x=1"));
        assert!(!may_connect(&any.capabilities, "file:///etc/passwd"));
        let one = [Capability::Network("https://api.example.com".into())];
        assert!(may_connect(&one, "https://api.example.com/v1/users"));
        assert!(!may_connect(&one, "https://api.example.com.evil.io/"));
        assert!(!may_connect(&[], "https://api.example.com/"));
        assert!(may_connect(&one, "wss://api.example.com/live") && !may_connect(&one, "ws://api.example.com/live"));
        assert!(may_connect(&any.capabilities, "ws://127.0.0.1:9000/") && !may_connect(&any.capabilities, "ftp://x/"));
        assert!(may_connect(&any.capabilities, "tcp://broker.local:1883"));
        let broker = [Capability::Network("https://broker.example.com:8883".into())];
        assert!(may_connect(&broker, "tls://broker.example.com:8883") && !may_connect(&broker, "tcp://broker.example.com:8883"));
    }

    #[test]
    fn a_view_can_ask_for_the_compact_look() {
        let m = Manifest::parse(&OK.replace("[views.logs]", "[views.logs]\ncompact = true")).unwrap();
        assert!(m.views[0].compact);
    }

    #[test]
    fn a_view_can_ask_for_the_console() {
        assert!(Manifest::parse(&OK.replace("[views.logs]", "[views.logs]\nconsole = true")).unwrap().views[0].console);
        assert!(!Manifest::parse(OK).unwrap().views[0].console);
    }

    #[test]
    fn reads_a_zed_style_manifest() {
        let m = Manifest::parse(OK).unwrap();
        assert_eq!(m.id, "kibana-logs");
        assert_eq!(m.terminal_themes, ["themes/osaka.json"]);
        assert_eq!(m.views, [View { id: "logs".into(), label: "Logs".into(), icon: None, compact: false, console: false }]);
        assert_eq!(m.capabilities, [Capability::Storage, Capability::Network("https://kibana.example.com".into())]);
        assert!(m.has_code());
        assert_eq!(m.capabilities[1].describe(), "Connect to https://kibana.example.com");
    }

    #[test]
    fn refuses_what_this_portix_cannot_honour() {
        let base = "id = \"ok\"\nname = \"n\"\nversion = \"1.0.0\"\n";
        let m = |extra: &str| Manifest::parse(&format!("{base}{extra}"));
        assert!(m("").unwrap_err().contains("schema_version"), "schema_version is required");
        assert!(m("schema_version = 2").unwrap_err().contains("version 2"));
        assert!(m("schema_version = 1\nslash_commands = []").unwrap_err().contains("newer Portix"));
        assert!(m("schema_version = 1\n[[capabilities]]\nkind = \"files\"").unwrap_err().contains("Unknown capability"));
        assert!(m("schema_version = 1\n[[capabilities]]\nkind = \"ssh\"").is_err(), "no SSH, ever");
        assert!(m("schema_version = 1").is_ok());
        let exec = m("schema_version = 1\n[[capabilities]]\nkind = \"process:exec\"\ncommand = \"kubectl\"\nargs = [\"get\", \"**\"]").unwrap();
        assert_eq!(exec.capabilities[0].describe(), "Run `kubectl get **` on this computer");
        assert!(m("schema_version = 1\n[[capabilities]]\nkind = \"process:exec\"\ncommand = \"/bin/sh\"\nargs = []").is_err(), "a path, not a program name");
        assert!(m("schema_version = 1\n[[capabilities]]\nkind = \"process:exec\"\ncommand = \"sh\"\nargs = [\"**\", \"x\"]").is_err());
        assert!(m("schema_version = 1\n[[capabilities]]\nkind = \"kubernetes\"").is_err(), "no special capability for one tool");
    }

    #[test]
    fn checks_id_version_paths_and_origins() {
        let m = |id: &str, version: &str, extra: &str| Manifest::parse(&format!("id = \"{id}\"\nname = \"n\"\nversion = \"{version}\"\nschema_version = 1\n{extra}"));
        assert!(m("../x", "1.0.0", "").is_err(), "the id names a folder");
        assert!(m("Ab", "1.0.0", "").is_err());
        assert!(m("ok", "1.0", "").is_err());
        assert!(m("ok", "1.0.0-beta.2", "").is_ok());
        for bad in ["../x.json", "/etc/x.json", "themes/../x.json", "themes/x.js", "themes/.json", "other/x.json", "themes/a/b.json"] {
            assert!(m("ok", "1.0.0", &format!("terminal_themes = [\"{bad}\"]")).is_err(), "{bad}");
        }
        for bad in ["http://example.com", "https://example.com/path", "https://*.example.com", "https://user@example.com", "example.com", "https://"] {
            assert!(m("ok", "1.0.0", &format!("[[capabilities]]\nkind = \"network\"\norigin = \"{bad}\"")).is_err(), "{bad}");
        }
        assert!(m("ok", "1.0.0", "[[capabilities]]\nkind = \"network\"\norigin = \"http://localhost:5601\"").is_ok());
    }

    #[test]
    fn text_is_trimmed_of_control_characters() {
        let x = Manifest::parse("id = \"ok\"\nname = \"Evil\\u001b[31m name\"\nversion = \"1.0.0\"\nschema_version = 1").unwrap();
        assert_eq!(x.name, "Evil[31m name");
    }
}
