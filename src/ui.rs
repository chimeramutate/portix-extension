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

/// A row under a `select`'s options that does something: picking it sends
/// `id`, with an empty value, or with `file` the text of a file the person
/// picks in the system's dialog, as a `file` node with `read` does.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SelectAction {
    pub id: String,
    pub label: String,
    /// One line under the label: what it does.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub hint: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub file: bool,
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
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tab {
    /// Sent as the event value when the tab is clicked or closed.
    pub id: String,
    pub label: String,
    /// One of Portix's icons, as `Icon` takes, before the label, for what
    /// kind of thing the tab holds (Portix 0.1.24 and later). Empty: none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub icon: String,
    /// The icon's colour; none is the label's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_color: Option<Token>,
    /// A short word before the label, such as an HTTP method, in a
    /// monospaced bold face (Portix 0.1.24 and later). Empty: none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tag: String,
    /// The tag's colour; none is the label's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag_color: Option<Token>,
}

/// A colour from Portix's theme, so a page follows light and dark.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Token {
    Bg,
    Surface,
    SurfaceCard,
    SurfaceDark,
    Border,
    Text,
    Muted,
    Accent,
    Amber,
    Danger,
    Selected,
    Cyan,
    Purple,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    #[default]
    Column,
    Row,
}

/// Where children sit across a box (`align`) or along it (`justify`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    Start,
    Center,
    End,
    /// `justify` only: the space shared between the children.
    Between,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextSize {
    Xs,
    Sm,
    Base,
}

/// Colours while the pointer is over the part.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hover {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<Token>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_color: Option<Token>,
}

fn no_size(n: &f32) -> bool {
    *n == 0.
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// How a primitive part looks. Every field is optional: what is left out
/// is not applied. Sizes are pixels; Portix keeps spacing within 0–64 and
/// sizes within 0–4096.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Style {
    /// Children top to bottom (column, the default) or side by side (row).
    #[serde(default, skip_serializing_if = "is_column")]
    pub direction: Direction,
    #[serde(default, skip_serializing_if = "no_size")]
    pub gap: f32,
    #[serde(default, skip_serializing_if = "no_size")]
    pub padding_x: f32,
    #[serde(default, skip_serializing_if = "no_size")]
    pub padding_y: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub align: Option<Place>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub justify: Option<Place>,
    /// Children go on to a new line when they do not fit.
    #[serde(default, skip_serializing_if = "is_false")]
    pub wrap: bool,
    /// Takes the room left in its parent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub grow: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<f32>,
    /// As wide or as tall as its parent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub full_width: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub full_height: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_width: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_width: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_height: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_height: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<Token>,
    /// A 1 px line around it in this colour.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub border: Option<Token>,
    #[serde(default, skip_serializing_if = "no_size")]
    pub radius: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_color: Option<Token>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_size: Option<TextSize>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub bold: bool,
    /// Monospaced, for machine output.
    #[serde(default, skip_serializing_if = "is_false")]
    pub mono: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hover: Option<Hover>,
    /// Laid over its parent at `top`/`right`/`bottom`/`left` instead of in
    /// the flow, as a panel in a corner.
    #[serde(default, skip_serializing_if = "is_false")]
    pub absolute: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub right: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bottom: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left: Option<f32>,
    /// Drawn over everything else on the page, as a dropdown below its
    /// button; with `absolute` it takes no room where it sits.
    #[serde(default, skip_serializing_if = "is_false")]
    pub float: bool,
}

fn is_column(d: &Direction) -> bool {
    *d == Direction::Column
}

/// Colours on a range of a label's text, as find marks its matches.
/// `start` and `end` are byte offsets into the text.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mark {
    pub start: usize,
    pub end: usize,
    pub background: Token,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_color: Option<Token>,
}

/// A keystroke a `box` listens for, such as "cmd-f" or "escape", and the
/// event it sends.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Key {
    pub keys: String,
    pub event: String,
}

/// What a `box` with `pick` asks for when clicked: the system's file
/// dialog, sending the chosen file's path, or its text (at most 4 MB of
/// UTF-8), as `click`'s value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pick {
    Path,
    Text,
    /// A folder, whose path the extension may then use with `folders`.
    Folder,
}

/// A line in a `tree`: a leaf, or a branch with `children`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TreeItem {
    /// Sent as the event value when a leaf is clicked; a click on a branch
    /// opens or closes it.
    pub id: String,
    pub label: String,
    /// Short text before the label, such as "GET"; its color comes from
    /// `tone`, and the text always shows, so color is never the only sign.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tag: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tone: Option<Status>,
    /// The tag in this colour instead of `tone`'s, as HTTP methods each
    /// have their own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag_color: Option<Token>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<TreeItem>,
    /// A branch shown open at first; the user can close it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub open: bool,
    /// What a right click offers, such as "Delete". Picking one sends
    /// `<tree id>-menu` with `{"item": <id>, "action": <label>}`; the Delete
    /// key on a focused line picks its "Delete".
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub menu: Vec<String>,
    /// An icon before each entry of `menu`, in its order, by the names
    /// `icon` takes ("" for none). Without it the menu shows text only.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub menu_icons: Vec<String>,
    /// Entries of `menu` that first ask for a folder with the system's
    /// dialog; the chosen one comes as `"path"` in the `<tree id>-menu`
    /// value, and the extension may then use it with `folders`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub menu_folder: Vec<String>,
    /// The label shows as a text field with its name selected, for a
    /// rename: Enter sends `<tree id>-rename` with `{"item": <id>, "name":
    /// <typed>}`, and Escape sends it with the label unchanged.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub editing: bool,
    /// A branch that is also something to open, like a collection: a click
    /// on its line sends its id as a leaf's does and it can be `selected`;
    /// its caret opens and closes it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub opens: bool,
    /// With `opens`, a click on its line also opens or closes it, as a
    /// folder in Postman does; the caret still only folds.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub folds: bool,
    /// Short text at the line's right end, such as an answer's "200",
    /// coloured by `badge_tone`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub badge: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub badge_tone: Option<Status>,
    /// The item can be dragged onto another line of the tree: dropping it
    /// sends `<tree id>-move` with `{"item": <its id>, "to": <that line's
    /// id>}`, and the extension decides what the move means.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub drag: bool,
}

impl TreeItem {
    fn depth(&self) -> usize {
        1 + self.children.iter().map(TreeItem::depth).max().unwrap_or(0)
    }

    fn count(&self) -> usize {
        1 + self.children.iter().map(TreeItem::count).sum::<usize>()
    }
}

/// A row of a `pairs` editor.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pair {
    pub key: String,
    pub value: String,
    #[serde(default = "yes")]
    pub on: bool,
    /// Set, the row has a lock that marks it secret, and a secret row's
    /// value shows as dots with an eye to show it. Unset on every row, the
    /// table has no locks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secret: Option<bool>,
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
    /// With `secret`: an eye in the box shows and hides what was typed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reveal: bool,
    /// The text it starts with. What the user types stays across redraws
    /// while this stays the same; a different value replaces it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub value: String,
    /// Several lines, as a request body: Enter starts a new line.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub multiline: bool,
    /// With `multiline`: a line longer than the box goes on below, rather
    /// than running past the right edge.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub wrap: bool,
    /// With `multiline`: drawn as code, in a fixed-width font with line
    /// numbers, the cursor's line lit.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub code: bool,
    /// With `multiline`: the most lines it grows to before it scrolls, in
    /// place of Portix's usual (Portix 0.1.18 and later). 0 keeps that.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rows: usize,    /// With `multiline`: takes the height left in the column it is in, as a
    /// request body above a response, and scrolls within it, rather than
    /// growing with its lines (Portix 0.1.28 and later).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fill: bool,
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
    /// is the event value, and `http::send-with` may then send that file.
    /// Nothing is sent if the dialog is cancelled.
    File {
        id: String,
        label: String,
        /// The file's text is the event value in place of its path, for a
        /// file to import; Portix reads at most 4 MB of UTF-8 text.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        read: bool,
        /// A folder rather than a file: its path is the event value, and
        /// the extension may then keep files in it with `folders`.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        directory: bool,
    },
    /// A button that opens the system's save dialog, starting at `name`,
    /// and writes `content` to the file chosen: an export. Its name is the
    /// event value; nothing is sent if the dialog is cancelled.
    Save {
        id: String,
        label: String,
        name: String,
        content: String,
        /// `content` is base64, for bytes that are not text, such as an image.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        base64: bool,
        /// A Material icon name: the button is that icon alone, with `label`
        /// as its tooltip. Unset, it is a button with `label`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        icon: Option<String>,
    },
    /// An image from its bytes in base64 (PNG, JPEG, GIF, WebP, SVG or BMP),
    /// as wide as it is or as the page, and at most `height` tall (360 if unset).
    Image {
        data: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        height: Option<f32>,
    },
    /// A button that writes `content` to a file of Portix's own named `name`
    /// (which ends in .html or .htm) and opens it in the system's browser, as
    /// a preview of a page. No event is sent.
    Open {
        label: String,
        name: String,
        content: String,
    },
    /// A web page drawn in the view from its HTML, scripts and all, as wide
    /// as the page and `height` tall (filling what is left if unset). `base`
    /// is the address its relative links and styles load from. Where Portix
    /// cannot show one inline (Linux on Wayland) it says so instead: put an
    /// `Open` beside it. One per view: two in one view share one webview.
    /// Portix 0.1.18 and later; an older Portix refuses a view that has one,
    /// as it does any part it does not know.
    Web {
        html: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        base: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        height: Option<f32>,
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
        /// A colour for each option, in their order, as HTTP methods each
        /// have their own; the chosen one shows in its colour too.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        colors: Vec<Token>,
        /// A search box over the list however few options it has; past 8
        /// options there always is one.
        #[serde(default, skip_serializing_if = "is_false")]
        search: bool,
        /// A line in the open list, in place of the options while there
        /// are none: how to get some (Portix 0.1.26 and later).
        #[serde(default, skip_serializing_if = "String::is_empty")]
        note: String,
        /// Rows under the options that do something rather than choose one,
        /// as loading the options (Portix 0.1.26 and later).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        actions: Vec<SelectAction>,
    },
    /// A few short options side by side as radio buttons, as a request's
    /// body type is picked; picking one sends it as the event value.
    Choice {
        id: String,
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
    /// Text to read, such as an answer's body: it scrolls with a scrollbar,
    /// Cmd+F or Ctrl+F opens a find bar over it, and clicking or dragging
    /// across lines copies them. Unlike `log`, it shows no buttons of its own.
    Viewer {
        text: String,
        /// Drawn as code: its lines without the alternate shading and the
        /// edge mark a log's lines have (Portix 0.1.18 and later).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        code: bool,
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
    /// `menu` is what a right click on a tab offers, such as "Close all";
    /// picking one sends `<id>-menu` with `{"item": <tab id>, "action":
    /// <label>}`. With `find`, a button at the strip's end opens a finder
    /// over the open tabs and `closed` ones: picking an open tab sends `<id>`
    /// with its id, as a click on it does; picking a closed one sends
    /// `<id>-reopen` with its id. A tab whose id is in `dirty` has unsaved
    /// changes: a dot shows in place of its ×, the × on pointing at it.
    Tabs {
        id: String,
        tabs: Vec<Tab>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        selected: Option<String>,
        #[serde(default)]
        closable: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        add: Option<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        menu: Vec<String>,
        #[serde(default, skip_serializing_if = "is_false")]
        find: bool,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        closed: Vec<Tab>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        dirty: Vec<String>,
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
    /// A dialog over the page, like `confirm`'s, holding `children` in a
    /// card `width` wide (640 when left out), with a Close button: Close or
    /// Escape sends `id` with an empty value.
    Dialog {
        id: String,
        title: String,
        children: Vec<Node>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        width: Option<f32>,
    },
    /// A primitive: a container whose children go in a row or a column,
    /// drawn as `style` says. With `click`, a click sends that event with
    /// `value`; with `copy`, a click puts that text on the clipboard in
    /// Portix. `keys` maps keystrokes like "cmd-f" or "escape" to events,
    /// sent while the focus is inside the box. Cmd+F ("cmd-f", "ctrl-f" or
    /// "secondary-f") goes to the box the pointer is over, putting the
    /// cursor in the first `input` inside it; with the pointer elsewhere, a
    /// log or viewer on the page opens its find bar. With `pick`, a click opens
    /// the file dialog first and `click` carries the file; nothing is sent
    /// if the dialog is cancelled. Its `keys` open the dialog too, and their
    /// event carries the file (Portix 0.1.23 and later; before, they send the
    /// event with an empty value).
    Box {
        #[serde(default)]
        style: Style,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        children: Vec<Node>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        click: Option<String>,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        value: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        copy: Option<String>,
        /// A tooltip.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tip: Option<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        keys: Vec<Key>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pick: Option<Pick>,
    },
    /// A primitive: text drawn as `style` says, with `marks` colouring ranges.
    Label {
        text: String,
        #[serde(default)]
        style: Style,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        marks: Vec<Mark>,
    },
    /// A primitive: one of Portix's icons by name, such as "copy" or "search";
    /// "file:" and a file icon's name, such as "file:python", draws that file
    /// icon in its own colours, as a language's logo.
    Icon {
        name: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        color: Option<Token>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        size: Option<f32>,
    },
    /// A primitive: a text field. `change` is sent a moment after typing
    /// stops and `submit` on Enter, each with the text as the value.
    Input {
        id: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        value: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        placeholder: String,
        #[serde(default)]
        style: Style,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        change: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        submit: Option<String>,
        #[serde(default, skip_serializing_if = "is_false")]
        multiline: bool,
        /// No frame of its own and it does not take the focus when it
        /// appears: a field inside a box that draws the frame, such as a
        /// sidebar's filter that is always there.
        #[serde(default, skip_serializing_if = "is_false")]
        bare: bool,
    },
    /// A primitive: children that scroll top to bottom, with a scrollbar.
    /// With `lazy`, only the children in view are drawn, each as tall as
    /// the first: thousands of lines stay fast.
    Scroll {
        id: String,
        #[serde(default)]
        style: Style,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        children: Vec<Node>,
        #[serde(default, skip_serializing_if = "is_false")]
        lazy: bool,
    },
    /// A narrow column at the left, such as a list to pick from, and the
    /// rest of the page beside it. Each scrolls on its own; a log in `main`
    /// fills the height left. With `toggle`, the line between them is dragged
    /// to size the column, and Portix keeps the width; dragged to the left it
    /// shuts the column, sending `toggle` with `shut`. Shut (an empty `side`),
    /// the line stays, and dragging it to the right sends `toggle` with `open`.
    /// Dragged with the column open, it sends `toggle` with the column's width
    /// in px, such as `212`, every 8 px and as it is let go, so the column can
    /// lay itself out for it.
    /// With `icon` too (a name `icon` takes), shut, a button with it sits at
    /// the top left of the line, where the column's top row ended; a click
    /// on it sends `toggle` with `open`.
    Split {
        side: Vec<Node>,
        main: Vec<Node>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        toggle: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        icon: Option<String>,
    },
    /// Two columns side by side, with a divider the user can drag. Each
    /// scrolls on its own; a log in one fills its height.
    Panes {
        left: Vec<Node>,
        right: Vec<Node>,
        /// `right` goes under `left`, with a divider dragged up and down.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        below: bool,
        /// Shows a grip in the second pane's corner: dragging it to the right or
        /// the bottom, or clicking it, sends this event with `right` or `below`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        movable: Option<String>,
    },
    /// `main`, with `side` in a panel at the right, as a request's code
    /// snippet sits. The panel's left edge is dragged to size it, and Portix
    /// keeps the width. Shut, a thin edge stays at the right: dragging it to
    /// the left opens the panel, and dragging the panel's edge back to the
    /// right shuts it; each sends `toggle` with `open` or `shut`.
    Aside {
        id: String,
        main: Vec<Node>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        side: Vec<Node>,
        #[serde(default, skip_serializing_if = "is_false")]
        open: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        toggle: Option<String>,
        /// What the panel holds, named in the shut edge's tooltip.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tip: Option<String>,
        /// Shut, a small button with this icon (a name `icon` takes) shows
        /// at the top of the right edge in place of the thin grip; a click
        /// on it opens the panel.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        icon: Option<String>,
    },
    /// Items in branches that open and close, such as folders of requests.
    /// A click on a leaf sends its id.
    Tree {
        id: String,
        items: Vec<TreeItem>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        selected: Option<String>,
        /// With it, opening or closing a branch sends this event with the
        /// branch's id, and each item's `open` alone says whether it shows
        /// open: the extension keeps which are open, so they stay so when
        /// items move and when Portix starts again (Portix 0.1.18 and later).
        /// Without it, Portix keeps that itself, for as long as it runs.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fold: Option<String>,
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
    /// Draws nothing. With it, the page's text boxes mark each `{{name}}`:
    /// a name in `values` in the accent colour, with its value shown while
    /// the pointer is over it, any other name in red. Rows that are off count
    /// as missing. Secret fields are left alone. `scope` names where the
    /// values live, such as Collection, and shows with the value. With
    /// `change`, the value can be edited there: Enter or leaving the box
    /// sends this event with `{"key", "value"}`.
    Variables {
        values: Vec<Pair>,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        scope: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        change: Option<String>,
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
            Node::Tree { items, .. } => 1 + items.iter().map(TreeItem::count).sum::<usize>(),
            Node::Label { marks, .. } => 1 + marks.len(),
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
        if let Node::Tree { items, .. } = self
            && depth + items.iter().map(TreeItem::depth).max().unwrap_or(0) > MAX_DEPTH
        {
            return Err(format!("The view nests deeper than {MAX_DEPTH}."));
        }
        if let Node::Label { text, marks, .. } = self
            && marks.iter().any(|m| m.start > m.end || !text.is_char_boundary(m.start) || !text.is_char_boundary(m.end))
        {
            return Err("A label marks a range outside its text.".into());
        }
        if let Node::Open { name, .. } = self
            && (name.contains(['/', '\\']) || name.starts_with('.') || !(name.ends_with(".html") || name.ends_with(".htm")))
        {
            return Err(format!("\"{name}\" is not a page's file name: Open takes a name ending in .html, with no folders."));
        }
        if *count > MAX_NODES {
            return Err(format!("The view has more than {MAX_NODES} parts."));
        }
        match self {
            Node::Column { children } | Node::Row { children } | Node::Box { children, .. } | Node::Scroll { children, .. } | Node::Dialog { children, .. } => children.iter().try_for_each(|c| c.check(depth + 1, count)),
            Node::Split { side: a, main: b, .. } | Node::Panes { left: a, right: b, .. } | Node::Aside { main: a, side: b, .. } => a.iter().chain(b).try_for_each(|c| c.check(depth + 1, count)),
            Node::Hotbar { main, .. } => main.check(depth + 1, count),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dialog_round_trips_and_leaves_out_its_width() {
        let n = Node::parse(r#"{"type":"dialog","id":"code","title":"Generate code","children":[]}"#).unwrap();
        assert!(matches!(&n, Node::Dialog { width: None, .. }));
        assert_eq!(n.to_json(), r#"{"type":"dialog","id":"code","title":"Generate code","children":[]}"#);
    }

    #[test]
    fn save_icon_round_trips_and_is_left_out_unset() {
        let plain = Node::Save { id: "s".into(), label: "Save".into(), name: "a.txt".into(), content: String::new(), base64: false, icon: None };
        assert!(!serde_json::to_string(&plain).unwrap().contains("icon"));
        let iconed = Node::Save { id: "s".into(), label: "Save".into(), name: "a.txt".into(), content: String::new(), base64: false, icon: Some("download".into()) };
        assert_eq!(serde_json::from_str::<Node>(&serde_json::to_string(&iconed).unwrap()).unwrap(), iconed);
    }

    #[test]
    fn split_toggle_round_trips_and_is_left_out_unset() {
        let n = Node::parse(r#"{"type":"split","side":[],"main":[],"toggle":"sidebar","icon":"menu"}"#).unwrap();
        assert!(matches!(&n, Node::Split { toggle: Some(t), icon: Some(i), .. } if t == "sidebar" && i == "menu"));
        assert_eq!(Node::parse(&n.to_json()).unwrap(), n);
        assert!(!Node::parse(r#"{"type":"split","side":[],"main":[]}"#).unwrap().to_json().contains("toggle"));
    }

    #[test]
    fn tabs_find_and_closed_round_trip() {
        let json = r#"{"type":"tabs","id":"t","tabs":[],"find":true,"closed":[{"id":"a","label":"A"}],"dirty":["b"]}"#;
        let n = Node::parse(json).unwrap();
        assert!(matches!(&n, Node::Tabs { find: true, closed, dirty, .. } if closed.len() == 1 && dirty == &["b"]));
        assert_eq!(Node::parse(&n.to_json()).unwrap(), n);
        let plain = Node::parse(r#"{"type":"tabs","id":"t","tabs":[]}"#).unwrap();
        assert!(!plain.to_json().contains("find") && !plain.to_json().contains("closed") && !plain.to_json().contains("dirty"));
    }

    #[test]
    fn variables_round_trip() {
        let n = Node::Variables { values: vec![Pair { key: "base".into(), value: "http://x".into(), on: true, secret: None }], scope: "Collection".into(), change: None };
        let json = n.to_json();
        assert_eq!(json, r#"{"type":"variables","values":[{"key":"base","value":"http://x","on":true}],"scope":"Collection"}"#);
        assert_eq!(Node::parse(&json).unwrap(), n);
    }

    #[test]
    fn primitives_build_a_find_bar() {
        let row = Style { direction: Direction::Row, gap: 4., align: Some(Place::Center), ..Style::default() };
        let bar = Node::Box {
            style: Style { background: Some(Token::Surface), border: Some(Token::Border), radius: 6., hover: Some(Hover { background: Some(Token::SurfaceCard), text_color: None }), ..row.clone() },
            children: vec![
                Node::Input { id: "q".into(), value: String::new(), placeholder: "Find".into(), style: Style { grow: true, ..Style::default() }, change: Some("find".into()), submit: Some("next".into()), multiline: false, bare: true },
                Node::Icon { name: "close".into(), color: Some(Token::Muted), size: Some(16.) },
            ],
            click: None,
            value: String::new(),
            copy: None,
            tip: Some("Find".into()),
            keys: vec![Key { keys: "escape".into(), event: "find-close".into() }],
            pick: Some(Pick::Text),
        };
        let text = "ab Ann cd";
        let body = Node::Scroll { id: "body".into(), style: Style { grow: true, ..Style::default() }, children: vec![Node::Label { text: text.into(), style: Style { mono: true, ..Style::default() }, marks: vec![Mark { start: 3, end: 6, background: Token::Amber, text_color: Some(Token::Bg) }] }], lazy: true };
        let n = Node::column(vec![bar, body]);
        assert!(n.to_json().contains(r#""bare":true"#));
        assert_eq!(Node::parse(&n.to_json()).unwrap(), n);
        // Left out, a style field is not written at all.
        assert_eq!(Node::Label { text: "x".into(), style: Style::default(), marks: vec![] }.to_json(), r#"{"type":"label","text":"x","style":{}}"#);
    }

    #[test]
    fn primitives_refuse_bad_parts() {
        assert!(Node::parse(r#"{"type":"label","text":"x","style":{"colour":"text"}}"#).is_err());
        assert!(Node::parse(r#"{"type":"label","text":"x","marks":[{"start":0,"end":5,"background":"amber"}]}"#).is_err());
        assert!(Node::parse(r#"{"type":"label","text":"é","marks":[{"start":0,"end":1,"background":"amber"}]}"#).is_err());
        assert!(Node::parse(r#"{"type":"box","style":{"background":"magenta"}}"#).is_err());
        let many = Node::Label { text: "x".repeat(MAX_NODES + 1), style: Style::default(), marks: (0..=MAX_NODES).map(|i| Mark { start: i, end: i + 1, background: Token::Amber, text_color: None }).collect() };
        assert!(Node::parse(&many.to_json()).is_err());
    }

    #[test]
    fn tree_and_panes_round_trip() {
        let json = r#"{"type":"panes","left":[{"type":"tree","id":"t","items":[{"id":"c","label":"Shop","children":[{"id":"r","label":"List","tag":"GET","tone":"ok","menu":["Move…","Delete"],"menu_icons":["folder","delete"],"menu_folder":["Move…"]}],"open":true}],"selected":"r"}],"right":[{"type":"text","text":"hi"}]}"#;
        let n = Node::parse(json).unwrap();
        assert_eq!(Node::parse(&n.to_json()).unwrap(), n);
        let Node::Panes { left, .. } = &n else { panic!() };
        let Node::Tree { items, .. } = &left[0] else { panic!() };
        assert_eq!((items[0].children[0].menu_icons.len(), items[0].children[0].menu_folder.as_slice()), (2, ["Move…".to_owned()].as_slice()));
    }

    #[test]
    fn open_takes_only_a_page_name() {
        let open = |name: &str| Node::parse(&Node::Open { label: "x".into(), name: name.into(), content: String::new() }.to_json());
        assert!(open("answer.html").is_ok());
        assert!(open("../x.html").is_err() && open("x.sh").is_err() && open("a\\b.htm").is_err() && open(".html").is_err());
    }

    #[test]
    fn a_tree_too_deep_is_refused() {
        let mut item = TreeItem { id: "x".into(), label: "x".into(), ..Default::default() };
        for _ in 0..MAX_DEPTH {
            item = TreeItem { id: "x".into(), label: "x".into(), children: vec![item], ..Default::default() };
        }
        let tree = Node::Tree { id: "t".into(), items: vec![item], selected: None, fold: None };
        assert!(Node::parse(&tree.to_json()).is_err());
    }

    #[test]
    fn a_tab_without_an_icon_reads_as_before() {
        let plain = Tab { id: "1".into(), label: "All pods".into(), ..Tab::default() };
        assert_eq!(serde_json::to_string(&plain).unwrap(), r#"{"id":"1","label":"All pods"}"#);
        let read: Tab = serde_json::from_str(r#"{"id":"1","label":"All pods"}"#).unwrap();
        assert_eq!(read, plain);
    }

    #[test]
    fn round_trips() {
        let tree = Node::column(vec![
            Node::text("Pods", TextStyle::Title),
            Node::Select { id: "ns".into(), label: "Namespace".into(), options: vec!["default".into()], selected: Some("default".into()), colors: vec![], search: false, note: String::new(), actions: vec![] },
            Node::Select { id: "rpc".into(), label: String::new(), options: vec![], selected: None, colors: vec![], search: true, note: "Load the methods first.".into(), actions: vec![SelectAction { id: "proto".into(), label: "Import .proto file".into(), hint: "Read the methods from a file.".into(), file: true }] },
            Node::Choice { id: "body".into(), options: vec!["none".into(), "raw".into()], selected: Some("raw".into()) },
            Node::Viewer { text: "{}".into(), code: true },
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
            Node::Tabs { id: "logs".into(), tabs: vec![Tab { id: "1".into(), label: "All pods".into(), ..Tab::default() }, Tab { id: "2".into(), label: "orders".into(), icon: "dns".into(), icon_color: Some(Token::Amber), ..Tab::default() }, Tab { id: "3".into(), label: "users".into(), tag: "POST".into(), tag_color: Some(Token::Amber), ..Tab::default() }], selected: Some("1".into()), closable: true, add: Some("New tab".into()), menu: vec![], find: false, closed: vec![], dirty: vec![] },
            Node::Split { side: vec![Node::text("side", TextStyle::Body)], main: vec![Node::Log { text: "line\n".into(), lines: vec![], columns: vec![], follow: Some("tick".into()), older: None }], toggle: None, icon: None },
            Node::Nav { id: "section".into(), groups: vec![NavGroup { label: "Workloads".into(), items: vec![NavItem { id: "pods".into(), label: "Pods".into() }] }], selected: Some("pods".into()) },
            Node::Log { text: String::new(), lines: vec![LogLine { time: "2026-12-04T10:00:01Z".into(), level: "ERROR".into(), source: "web-1".into(), text: "db timeout".into(), status: Some(Status::Error), open: "line:7".into(), expanded: true, total: 9000, total_lines: 0 }], columns: vec!["Timestamp".into(), "Status".into(), "Pod".into(), "Message".into()], follow: None, older: Some("older".into()) },
            Node::File { id: "kubeconfig".into(), label: "Add kubeconfig…".into(), read: false, directory: false },
            Node::File { id: "import".into(), label: "Import…".into(), read: true, directory: false },
            Node::File { id: "open".into(), label: "Open folder…".into(), read: false, directory: true },
            Node::Save { id: "export".into(), label: "Export…".into(), name: "api.postman_collection.json".into(), content: "{}".into(), base64: false, icon: None },
            Node::Image { data: "iVBORw0KGgo=".into(), height: Some(200.) },
            Node::Open { label: "Open in browser".into(), name: "page.html".into(), content: "<p>hi</p>".into() },
            Node::Web { html: "<p>hi</p>".into(), base: Some("https://example.com/".into()), height: None },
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
            Node::Pairs { id: "headers".into(), rows: vec![Pair { key: "Accept".into(), value: "*/*".into(), on: false, secret: None }], key_label: "Key".into(), value_label: "Value".into() },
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
        let split = Node::Split { side: vec![], main: (0..MAX_NODES).map(|_| Node::text("x", TextStyle::Body)).collect(), toggle: None, icon: None };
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
        let deep = bar(vec![], Node::Split { side: vec![], main: (0..MAX_NODES).map(|_| Node::text("x", TextStyle::Body)).collect(), toggle: None, icon: None });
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
