//! The UI an extension draws: a tree of nodes, as JSON, which Portix renders
//! in its own style. An extension builds it with these types and returns
//! `serde_json::to_string(&node)` from `render`.
//!
//! Portix checks every tree it gets ([`Node::parse`]): too deep, too many
//! nodes or too much text is refused, so an extension cannot freeze the app.

use serde::{Deserialize, Serialize};

/// Deepest nesting Portix draws.
pub const MAX_DEPTH: usize = 24;
/// Most nodes in one tree; a table row counts as one.
pub const MAX_NODES: usize = 5000;
/// Most bytes of JSON in one tree.
pub const MAX_BYTES: usize = 4 << 20;
/// Most tiles in a `hotbar`.
pub const MAX_HOTBAR: usize = 64;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextStyle {
    #[default]
    Body,
    Title,
    Muted,
    /// Machine output: names, paths, ids.
    Mono,
    Error,
}

/// A row's state, shown as a label with a color, never color alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Ok,
    Warning,
    Error,
    Neutral,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Row {
    /// Sent as the event value when the row is clicked.
    pub id: String,
    pub cells: Vec<String>,
    /// Colors the first cell's label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<Status>,
}

/// One card in a `cards` grid.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Card {
    /// Sent as the event value when the card is clicked.
    pub id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub subtitle: String,
    /// A short label in the corner, like a type.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub badge: String,
}

/// How far a step got.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepState {
    Done,
    Failed,
    Waiting,
}

/// One step in a `steps` row.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Step {
    pub label: String,
    pub state: StepState,
    /// What it found, or why it failed.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub detail: String,
}

/// One line of a `log`, in columns: when, its level, from where, what. A
/// `status` colors the line, as for an error or a warning.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LogLine {
    /// An RFC 3339 time (`2026-12-04T10:00:01.5+07:00`) is shown in the
    /// user's local time with its day; any other text is shown as it is.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub time: String,
    /// The line's level as a short word, like ERROR, WARN or INFO.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub level: String,
    /// What wrote it, like a pod and container.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub source: String,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<Status>,
    /// Set on a line whose `text` was cut short: under it Portix says how
    /// much more there is, with "Show more" and "Copy line", which send this
    /// as an event id with the value `more` or `copy`. The extension then
    /// sends the line again with its whole text and `expanded`; for `copy`,
    /// Portix copies it then.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub open: String,
    /// The line is sent whole after "Show more": Portix offers "Show less",
    /// which sends `open` with the value `less`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub expanded: bool,
    /// Characters in the whole message, when `text` is cut short.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub total: usize,
    /// Lines in the whole message, when it has more than one, like a stack
    /// trace: folded, `text` is its first line.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub total_lines: usize,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

/// A link in a `nav`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NavItem {
    /// Sent as the event value when it is clicked.
    pub id: String,
    pub label: String,
}

/// Links under a heading in a `nav`; no heading for an empty `label`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NavGroup {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
    pub items: Vec<NavItem>,
}

/// A tile in a `hotbar`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HotbarItem {
    /// Sent in the event value; unique in its hotbar.
    pub id: String,
    /// What the tile shows: at most 3 letters, such as initials.
    pub short: String,
    /// The tile's fill, as 0xRRGGBB; the letters are white.
    pub color: u32,
    /// The full name, shown when the pointer rests on the tile.
    pub title: String,
    /// What went wrong there last, if anything: a red dot on the tile, the
    /// text under the name in its tooltip.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub alert: String,
}

/// One tab in a `tabs` strip.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tab {
    /// Sent as the event value when the tab is clicked or closed.
    pub id: String,
    pub label: String,
}

/// A row of a `pairs` editor.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pair {
    pub key: String,
    pub value: String,
    #[serde(default = "yes")]
    pub on: bool,
}

fn yes() -> bool {
    true
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Field {
    /// The key it has in the JSON the form sends.
    pub name: String,
    pub label: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub placeholder: String,
    #[serde(default)]
    pub secret: bool,
    /// The text it starts with. What the user types stays across redraws
    /// while this stays the same; a different value replaces it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub value: String,
    /// Several lines, as a request body: Enter starts a new line.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub multiline: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Node {
    /// Children stacked top to bottom.
    Column {
        children: Vec<Node>,
    },
    /// Children side by side.
    Row {
        children: Vec<Node>,
    },
    Text {
        text: String,
        #[serde(default)]
        style: TextStyle,
    },
    /// Sends an event with an empty value.
    Button {
        id: String,
        label: String,
        #[serde(default)]
        primary: bool,
    },
    /// A button that opens the system's file dialog; the chosen file's path
    /// is the event value. Nothing is sent if the dialog is cancelled.
    File {
        id: String,
        label: String,
        /// The file's text is the event value in place of its path, for a
        /// file to import; Portix reads at most 4 MB of UTF-8 text.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        read: bool,
    },
    /// A button that opens the system's save dialog, starting at `name`,
    /// and writes `content` to the file chosen: an export. Its name is the
    /// event value; nothing is sent if the dialog is cancelled.
    Save {
        id: String,
        label: String,
        name: String,
        content: String,
    },
    /// Text fields and a button. Pressing the button sends the fields as a
    /// JSON object, `{"name": "text", …}`, as the event value. A `secret`
    /// field shows dots and is cleared after it is sent.
    Form {
        id: String,
        fields: Vec<Field>,
        /// The button's label; empty for none, in a form with `change`.
        submit: String,
        /// The fields side by side with the button at the end, without
        /// labels, as an address bar; it takes the row's width left.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        inline: bool,
        /// When set, Portix sends this event with the fields (the same JSON
        /// as the button) a moment after the user stops typing, so edits
        /// are kept without pressing the button.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        change: Option<String>,
    },
    /// Rows of a key and a value to edit, each with a box that turns it on
    /// or off and a × that removes it, and an empty row at the end that
    /// adds one: query parameters, headers. Each change sends `id` with
    /// all the rows as a JSON list of `{"key", "value", "on"}`.
    Pairs {
        id: String,
        rows: Vec<Pair>,
        /// What the key and value columns say when empty, such as Key and Value.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        key_label: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        value_label: String,
    },
    /// A choice; picking one sends it as the event value.
    Select {
        id: String,
        label: String,
        options: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        selected: Option<String>,
    },
    /// Rows to scan; clicking one sends its id.
    Table {
        id: String,
        columns: Vec<String>,
        rows: Vec<Row>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        selected: Option<String>,
        /// When set, a search box with this label sits above the rows, and
        /// Portix hides the rows without the typed text. Nothing is sent.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        search: Option<String>,
        /// When set, each row has a checkbox, ticked for the ids listed, to
        /// act on several rows at once. Ticking one sends `{id}-check` with
        /// the row's id; the box in the heading sends `{id}-check` with an
        /// empty value, for all rows or none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        checked: Option<Vec<String>>,
        /// Details to read and copy, not rows to open: long text wraps, and
        /// clicking a cell copies its text in Portix; nothing is sent.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        copy: bool,
    },
    /// Monospaced text that scrolls, like logs, with a find bar (Cmd+F or
    /// Ctrl+F) that highlights and counts matches.
    Log {
        #[serde(default, skip_serializing_if = "String::is_empty")]
        text: String,
        /// The lines in columns, in place of `text`; only the lines in view
        /// are drawn, so thousands stay fast.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        lines: Vec<LogLine>,
        /// Headings for the columns of `lines`: time, level, source and
        /// message. Empty: Time, Level, Source and Message.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        columns: Vec<String>,
        /// When set, Portix sends this event every 2 seconds while the log is
        /// on screen, and keeps the newest lines in view: a live log.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        follow: Option<String>,
        /// When set, Portix sends this event when the log is scrolled up to
        /// its first line, so older lines can be put before the ones shown;
        /// the list keeps its place. Leave it unset once there are no more.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        older: Option<String>,
    },
    /// Cards in a grid, like Portix's SSH profiles, with a search box when
    /// `search` is set; clicking one sends its id.
    Cards {
        id: String,
        cards: Vec<Card>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        search: Option<String>,
    },
    /// A list of links under headings, like a cluster explorer's sections;
    /// clicking one sends `id` with the link's id.
    Nav {
        id: String,
        groups: Vec<NavGroup>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        selected: Option<String>,
    },
    /// Tabs in a strip, as Portix's own. Clicking one sends `id` with the
    /// tab's id; its × sends `<id>-close` with the tab's id, when `closable`;
    /// the + at the end sends `<id>-add`, when `add` is set (its tooltip).
    Tabs {
        id: String,
        tabs: Vec<Tab>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        selected: Option<String>,
        #[serde(default)]
        closable: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        add: Option<String>,
    },
    /// Steps in a row, each done, failed or waiting, as Portix shows a
    /// connection being made.
    Steps {
        steps: Vec<Step>,
        /// When set, Portix sends this event as soon as the steps are on
        /// screen, so the next step runs while they show.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        next: Option<String>,
    },
    /// Nothing drawn: while it is on screen Portix sends `event` every 2
    /// seconds, as for a live log, so a page that is changing (pods being
    /// replaced) keeps itself up to date. Leave it out once nothing changes.
    Refresh { event: String },
    /// A question over the page, in a dialog that blocks the rest until it
    /// is answered: `confirm` labels the button that sends `id` with `yes`;
    /// Cancel sends `id` with an empty value.
    Confirm {
        id: String,
        title: String,
        text: String,
        confirm: String,
    },
    /// A narrow column at the left, such as a list to pick from, and the
    /// rest of the page beside it. Each scrolls on its own; a log in `main`
    /// fills the height left.
    Split {
        side: Vec<Node>,
        main: Vec<Node>,
    },
    /// A time range, as Kibana picks one: a button that opens quick ranges
    /// (`ranges`, like "Last 15 minutes") and an absolute range, a start and
    /// an end picked on a calendar in the user's local time. Picking a quick
    /// range sends it; applying an absolute one sends
    /// `{"from": "<RFC 3339>", "to": "<RFC 3339>"}` with the computer's offset.
    TimeRange {
        id: String,
        ranges: Vec<String>,
        /// The quick range in use; none while `from` and `to` are.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        selected: Option<String>,
        /// The absolute range in use or last picked, as RFC 3339.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        from: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        to: String,
    },
    /// Nothing to show yet: what happened and what to do next.
    Empty {
        title: String,
        text: String,
    },
    /// A column of tiles at the far left, such as the clusters a user
    /// opened, and `main` beside it. Events carry the node's `id` and:
    /// `open:<tile id>` for a click, `remove:<tile id>` from the tile's
    /// right-click menu, `move:<tile id>:<n>` when it is dragged to place
    /// `n`, and `add` for the + tile shown when `add` is set.
    Hotbar {
        id: String,
        items: Vec<HotbarItem>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        selected: Option<String>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        add: bool,
        main: Box<Node>,
    },
}

impl Node {
    pub fn column(children: Vec<Node>) -> Node {
        Node::Column { children }
    }

    pub fn row(children: Vec<Node>) -> Node {
        Node::Row { children }
    }

    pub fn text(text: impl Into<String>, style: TextStyle) -> Node {
        Node::Text { text: text.into(), style }
    }

    /// The tree as JSON, for `render` to return.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// Reads a tree an extension returned, within the limits.
    pub fn parse(json: &str) -> Result<Node, String> {
        if json.len() > MAX_BYTES {
            return Err(format!("The view is {} KB; Portix draws at most {} KB.", json.len() >> 10, MAX_BYTES >> 10));
        }
        let node: Node = serde_json::from_str(json).map_err(|e| format!("The view is not valid: {e}"))?;
        let mut count = 0;
        node.check(1, &mut count)?;
        Ok(node)
    }

    fn check(&self, depth: usize, count: &mut usize) -> Result<(), String> {
        if depth > MAX_DEPTH {
            return Err(format!("The view nests deeper than {MAX_DEPTH}."));
        }
        *count += match self {
            Node::Table { rows, .. } => 1 + rows.len(),
            Node::Pairs { rows, .. } => 1 + rows.len(),
            Node::Cards { cards, .. } => 1 + cards.len(),
            Node::Steps { steps, .. } => 1 + steps.len(),
            Node::Tabs { tabs, .. } => 1 + tabs.len(),
            Node::Nav { groups, .. } => 1 + groups.iter().map(|g| 1 + g.items.len()).sum::<usize>(),
            Node::Hotbar { items, .. } => 1 + items.len(),
            _ => 1,
        };
        if let Node::Hotbar { items, .. } = self {
            if items.len() > MAX_HOTBAR {
                return Err(format!("The hotbar has more than {MAX_HOTBAR} tiles."));
            }
            if let Some(t) = items.iter().find(|t| t.short.chars().count() > 3) {
                return Err(format!("The tile \"{}\" shows more than 3 letters.", t.short));
            }
            if items.iter().enumerate().any(|(i, t)| items[..i].iter().any(|u| u.id == t.id)) {
                return Err("Two hotbar tiles have the same id.".into());
            }
        }
        if *count > MAX_NODES {
            return Err(format!("The view has more than {MAX_NODES} parts."));
        }
        match self {
            Node::Column { children } | Node::Row { children } => children.iter().try_for_each(|c| c.check(depth + 1, count)),
            Node::Split { side, main } => side.iter().chain(main).try_for_each(|c| c.check(depth + 1, count)),
            Node::Hotbar { main, .. } => main.check(depth + 1, count),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        let tree = Node::column(vec![
            Node::text("Pods", TextStyle::Title),
            Node::Select { id: "ns".into(), label: "Namespace".into(), options: vec!["default".into()], selected: Some("default".into()) },
            Node::Table {
                id: "pods".into(),
                columns: vec!["Name".into(), "Status".into()],
                rows: vec![Row { id: "web-1".into(), cells: vec!["web-1".into(), "Running".into()], status: Some(Status::Ok) }],
                selected: None,
                search: Some("Search pods".into()),
                checked: Some(vec!["web-1".into()]),
                copy: true,
            },
            Node::Cards { id: "servers".into(), cards: vec![Card { id: "p1".into(), title: "prod".into(), subtitle: "Production".into(), badge: "SSH".into() }], search: Some("Search servers".into()) },
            Node::Steps { steps: vec![Step { label: "Server".into(), state: StepState::Done, detail: "connected".into() }, Step { label: "kubectl".into(), state: StepState::Failed, detail: String::new() }], next: Some("dial".into()) },
            Node::Tabs { id: "logs".into(), tabs: vec![Tab { id: "1".into(), label: "All pods".into() }], selected: Some("1".into()), closable: true, add: Some("New tab".into()) },
            Node::Split { side: vec![Node::text("side", TextStyle::Body)], main: vec![Node::Log { text: "line\n".into(), lines: vec![], columns: vec![], follow: Some("tick".into()), older: None }] },
            Node::Nav { id: "section".into(), groups: vec![NavGroup { label: "Workloads".into(), items: vec![NavItem { id: "pods".into(), label: "Pods".into() }] }], selected: Some("pods".into()) },
            Node::Log { text: String::new(), lines: vec![LogLine { time: "2026-12-04T10:00:01Z".into(), level: "ERROR".into(), source: "web-1".into(), text: "db timeout".into(), status: Some(Status::Error), open: "line:7".into(), expanded: true, total: 9000, total_lines: 0 }], columns: vec!["Timestamp".into(), "Status".into(), "Pod".into(), "Message".into()], follow: None, older: Some("older".into()) },
            Node::File { id: "kubeconfig".into(), label: "Add kubeconfig…".into(), read: false },
            Node::File { id: "import".into(), label: "Import…".into(), read: true },
            Node::Save { id: "export".into(), label: "Export…".into(), name: "api.postman_collection.json".into(), content: "{}".into() },
            Node::Refresh { event: "rollout".into() },
            Node::Confirm { id: "redeploy".into(), title: "Redeploy 2 deployments?".into(), text: "Their pods are replaced one by one.".into(), confirm: "Redeploy 2".into() },
            Node::TimeRange { id: "range".into(), ranges: vec!["Last 15 minutes".into()], selected: None, from: "2026-12-05T15:04:00+07:00".into(), to: "2026-12-05T16:04:00+07:00".into() },
            Node::Form {
                id: "rancher".into(),
                fields: vec![
                    Field { name: "token".into(), label: "API token".into(), placeholder: String::new(), secret: true, ..Default::default() },
                    Field { name: "body".into(), label: "Body".into(), value: "{\n}".into(), multiline: true, ..Default::default() },
                ],
                submit: "Log in".into(),
                inline: false,
                change: None,
            },
            Node::Form { id: "url".into(), fields: vec![Field { name: "url".into(), label: "URL".into(), ..Default::default() }], submit: "Send".into(), inline: true, change: Some("url-edit".into()) },
            Node::Pairs { id: "headers".into(), rows: vec![Pair { key: "Accept".into(), value: "*/*".into(), on: false }], key_label: "Key".into(), value_label: "Value".into() },
        ]);
        assert!(Node::parse(r#"{"type":"pairs","id":"p","rows":[{"key":"a","value":"b"}]}"#).is_ok_and(|n| matches!(n, Node::Pairs { rows, .. } if rows[0].on)), "a row is on unless it says");
        assert_eq!(Node::parse(&tree.to_json()).unwrap(), tree);
        assert!(tree.to_json().contains(r#""type":"select""#));
        assert!(tree.to_json().contains(r#""type":"file""#));
        assert!(tree.to_json().contains(r#""secret":true"#));
        assert!(tree.to_json().contains(r#""follow":"tick""#));
        assert!(tree.to_json().contains(r#""open":"line:7","expanded":true,"total":9000"#));
        assert!(tree.to_json().contains(r#""type":"time_range""#));
        // Older extensions, without the new fields, still read.
        assert!(Node::parse(r#"{"type":"log","text":"x"}"#).is_ok());
        assert!(Node::parse(r#"{"type":"table","id":"t","columns":[],"rows":[]}"#).is_ok());
    }

    #[test]
    fn refuses_trees_that_would_hurt() {
        let mut deep = Node::text("x", TextStyle::Body);
        for _ in 0..MAX_DEPTH {
            deep = Node::column(vec![deep]);
        }
        assert!(Node::parse(&deep.to_json()).unwrap_err().contains("deeper"));
        let wide = Node::column((0..MAX_NODES).map(|_| Node::text("x", TextStyle::Body)).collect());
        assert!(Node::parse(&wide.to_json()).unwrap_err().contains("more than"));
        let split = Node::Split { side: vec![], main: (0..MAX_NODES).map(|_| Node::text("x", TextStyle::Body)).collect() };
        assert!(Node::parse(&split.to_json()).unwrap_err().contains("more than"), "a split's parts count too");
        assert!(Node::parse(r#"{"type":"video","src":"x"}"#).is_err(), "unknown nodes are refused");
        assert!(Node::parse(r#"{"type":"text","text":"x","onclick":"y"}"#).is_err());
    }

    fn tile(id: &str, short: &str) -> HotbarItem {
        HotbarItem { id: id.into(), short: short.into(), color: 0x3b82f6, title: id.into(), alert: String::new() }
    }

    #[test]
    fn a_tile_without_an_alert_reads_as_fine() {
        let json = r#"{"type":"hotbar","id":"h","items":[{"id":"a","short":"A","color":255,"title":"a"}],"main":{"type":"text","text":"x"}}"#;
        let Node::Hotbar { items, .. } = Node::parse(json).unwrap() else { panic!() };
        assert_eq!(items[0].alert, "");
        let warned = HotbarItem { alert: "connection refused".into(), ..tile("b", "B") };
        assert!(serde_json::to_string(&warned).unwrap().contains("connection refused"));
    }

    fn bar(items: Vec<HotbarItem>, main: Node) -> Node {
        Node::Hotbar { id: "clusters".into(), items, selected: None, add: false, main: Box::new(main) }
    }

    #[test]
    fn hotbar_round_trips_and_its_main_is_checked() {
        let h = Node::Hotbar { id: "clusters".into(), items: vec![tile("local/dev", "DV")], selected: Some("local/dev".into()), add: true, main: Box::new(Node::text("x", TextStyle::Body)) };
        assert_eq!(Node::parse(&h.to_json()).unwrap(), h);
        let deep = bar(vec![], Node::Split { side: vec![], main: (0..MAX_NODES).map(|_| Node::text("x", TextStyle::Body)).collect() });
        assert!(Node::parse(&deep.to_json()).is_err(), "the parts inside main count");
    }

    #[test]
    fn hotbar_refuses_long_shorts_duplicate_ids_and_too_many_items() {
        let x = || Node::text("x", TextStyle::Body);
        assert!(Node::parse(&bar(vec![tile("a", "ABCD")], x()).to_json()).is_err());
        assert!(Node::parse(&bar(vec![tile("a", "ÜÖÄ")], x()).to_json()).is_ok(), "three letters, however many bytes");
        assert!(Node::parse(&bar(vec![tile("a", "A"), tile("a", "B")], x()).to_json()).is_err());
        assert!(Node::parse(&bar((0..=MAX_HOTBAR).map(|i| tile(&i.to_string(), "A")).collect(), x()).to_json()).is_err());
    }

}
