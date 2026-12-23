# portix-extension

Build extensions for [Portix](https://portix.netlify.app/), the SSH and SFTP client. An extension adds something to Portix: terminal themes, or tools with their own screens, such as [Kubernetes](https://github.com/chimeramutate/portix-kubernetes).

This repository has three parts:

- **`portix-extension`, a command-line tool.** It starts a new extension and checks one.
- **The `portix_extension` crate.** It holds the rules Portix applies when it installs an extension. Portix uses this same crate, so `portix-extension check` and Portix never disagree.
- **[`examples/`](examples).** Extensions to copy from.

Extensions work like [Zed's](https://zed.dev/docs/extensions): a folder with a manifest, files for what needs no code, and WebAssembly for what does.

## Quick start

```sh
cargo install --git https://github.com/chimeramutate/portix-extension
portix-extension new my-theme --name "My theme"
# edit my-theme/themes/my-theme.json
portix-extension check my-theme
```

Then, in Portix:

1. Open **Extensions** in the rail.
2. Click **Install dev extension…** and choose the `my-theme` folder.
3. Portix shows what the extension adds and what it asks to do. Click **Install**.

Your theme now appears in the terminal theme picker (the palette in the terminal footer), under **From extensions**.

To update an extension, raise its `version` and install the folder again. Portix keeps the extension's on/off switch.

## The folder

```text
my-theme/
  extension.toml       what it is, what it adds, what it may do
  themes/my-theme.json one file per terminal theme
  extension.wasm       code, for views
```

Portix copies only the files the manifest names. A link (symlink) is refused anywhere in the extension, because it could point at any file on the computer.

## `extension.toml`

```toml
id = "my-theme"              # a-z, 0-9 and -, 2 to 40 long; never changes
name = "My theme"
version = "0.1.0"            # 1.2.3, optionally 1.2.3-beta.1
schema_version = 1           # the manifest layout; this Portix reads 1
min_portix = "0.1.2"         # optional: the oldest Portix it works in
authors = ["Jane <jane@example.com>"]
description = "Deep blue, easy on the eyes."
repository = "https://github.com/jane/my-theme"

# Contributions: what it adds.
terminal_themes = ["themes/my-theme.json"]

[views.logs]                 # a screen of its own; needs extension.wasm
label = "Logs"
icon = "icons/logs.svg"      # its rail icon; use fill="currentColor" to follow the rail's colors
compact = true               # draw the view's built-in nodes at smaller sizes (default false)
console = true               # a Console bar at the view's foot with what the extension logged (default false; Portix 0.1.18)

# Capabilities: what it may do beyond its own files.
[[capabilities]]
kind = "storage"             # keep its own settings on this computer

[[capabilities]]
kind = "network"
origin = "https://kibana.example.com"   # exactly one origin per entry

[[capabilities]]
kind = "process:exec"        # run a program on this computer, as in Zed
command = "kubectl"
args = ["get", "**"]         # * = one argument, ** = the rest
```

Portix refuses the install, with the reason, in these cases:

- the manifest has a key, contribution or capability it doesn't know (so an extension written for a newer Portix never gets more than this one can show the user);
- `schema_version` is not 1;
- the `id`, `version`, or a path is invalid;
- a theme doesn't parse;
- a view is declared but there is no `extension.wasm`;
- this Portix is older than `min_portix`.

Set `min_portix` when your view uses a part of the SDK that came with a newer Portix, such as a new kind of node: an older Portix could not draw it. An already installed extension that needs a newer Portix is listed as not working, with the reason, and does not run. A Portix from before `min_portix` existed refuses it as a key it doesn't know, which also asks for a newer Portix.

### Capabilities

| `kind` | Grants | Rules |
|---|---|---|
| `storage` | Its own settings, private files and secrets on this computer | none |
| `network` | HTTP requests to `origin` | An `https://` origin. Plain `http://` is allowed only for `localhost`, `127.0.0.1` and `[::1]`. No path, no user name. `*` alone allows every http(s) address, for an HTTP client. |
| `process:exec` | Running one program on this computer, as in Zed | `command` is a program name found on `PATH`, never a path. `args` is the pattern the arguments must match: `*` matches one argument that does not start with `-` (so a name in a pattern cannot become an option such as `--all`), `?` one safe argument (letters, digits and `- . _ : @ / =`, not starting with `-`), `**` (last only) matches the rest, and `a|b|c` matches exactly one of those words. No shell runs on this computer, so nothing is expanded. Use `?` for names that reach a shell elsewhere, as `ssh host -- kubectl …` does on the server. |
| `ssh:exec` | Running one program on the SSH profiles the user allows, over Portix's SSH | The same `command` and `args` patterns as `process:exec`. Portix quotes each argument for the server's shell, and checks the server's host key as for any connection. |

An extension never gets the user's SSH profiles, terminals, passwords or keys. No capability grants them.

## Terminal themes

Each theme is a JSON file in `themes/`:

```json
{
  "name": "Harbor",
  "foreground": "#d6e2f0",
  "background": "#0f1b2a",
  "ansi": ["#1b2a3d", "#e06c75", "#7fc8a9", "#e5c07b", "#61a8f2", "#c39ac9", "#56c3d4", "#c9d6e3",
           "#4a5d75", "#f0838c", "#98dbbe", "#f2d398", "#8bc1fa", "#d7b4dc", "#7dd6e4", "#ffffff"]
}
```

- **Colors** are `#rrggbb`.
- **`ansi`** holds exactly 16 colors: black, red, green, yellow, blue, magenta, cyan, white, then the bright version of each, in the same order.
- **Names:** if another theme already uses the name, Portix adds your extension's name after it.

See [`examples/harbor-theme`](examples/harbor-theme).

## Views and code

A view gives the extension a screen and a rail entry. The extension's code, `extension.wasm`, describes the view as a tree of UI nodes, and Portix draws it in its own style. Portix calls the code in two cases:

- `render(view)` returns the view as JSON;
- `event(view, id, value)` runs when the user acts on something. Afterwards, Portix calls `render` again.

The interface is [`wit/portix.wit`](wit/portix.wit) (`portix:extension@0.1.0`).

### Write the code in Rust

Add a `[views.*]` entry to `extension.toml`, then create a library crate:

```toml
# Cargo.toml
[lib]
crate-type = ["cdylib"]

[dependencies]
portix-extension = { git = "https://github.com/chimeramutate/portix-extension", default-features = false, features = ["guest"] }
serde_json = "1"
```

```rust
use portix_extension::guest::{Guest, export_extension};
use portix_extension::ui::{Node, TextStyle};

struct Hello;

impl Guest for Hello {
    fn render(_view: String) -> String {
        Node::text("Hello from an extension", TextStyle::Title).to_json()
    }
    fn event(_view: String, _id: String, _value: String) {}
}

export_extension!(Hello);
```

Build it and copy the result into the extension folder:

```sh
rustup target add wasm32-wasip2
cargo build --target wasm32-wasip2 --release
cp target/wasm32-wasip2/release/<crate>.wasm extension.wasm
```

### What the code can call

- **`portix::extension::host::log`** and **`error`:** write a line to the extension's console, which the user opens from its page in Portix. The first line of a message shows; the rest opens under it. `error` marks it in red.
- **`portix::extension::process::run(command, args)`:** runs a program and returns its exit status, stdout and stderr. A call that no `process:exec` capability allows returns an error.
- **`portix::extension::process::run-all(calls)`:** several programs at once, up to 8 together, each allowed as `run` is; the answers come back in the order asked. For many short reads that would otherwise wait on each other, like one log per pod.
- **`portix::extension::storage::get(key)` / `set(key, value)`:** small text settings that stay after Portix quits, such as a list of files the user picked. It needs the `storage` capability; without it every call fails. An empty value removes the key. Portix keeps at most 64 KB per extension.
- **`portix::extension::secrets::get(key)` / `set(key, value)` / `remove(key)` / `keys()`:** passwords and tokens kept in the system's keychain (the Keychain on macOS, the Secret Service on Linux, the Credential Manager on Windows), never in the extension's files. A key is at most 200 characters, with no control characters. Same `storage` capability. Uninstalling the extension removes them.
- **`portix::extension::folders::home()` / `entries(path)` / `read(path)` / `write(path, content)` / `remove(path)`:** folders of text files, such as collections a team keeps in git: the extension's own folder (`home`), and folders the user chose for it with a `file` node with `directory`. A path must lie inside one of them, with no `..` and no link leading out; a file is at most 8 MB, and `write` makes the folders above it. A folder the user chose is never removed itself, nor when the extension is uninstalled. Same `storage` capability.
- **`portix::extension::files::write(name, content)` / `read(name)` / `remove(name)`:** private files in the extension's own folder (readable by this user only, at most 256 KB each), for a program that reads its settings from a file, or data larger than `storage` keeps. `write` returns the full path; `read` gives none for a missing file. Same `storage` capability.
- **`portix::extension::http::send(request)`:** an HTTP request (method, url, headers, body) and its answer: status, headers, body as text (at most 10 MB) and the time it took. It needs a `network` capability for the url's origin, or `*`. Redirects are followed, a 4xx or 5xx status is an answer, and Portix gives up after 30 s.
- **`portix::extension::http::send-with(request, settings, payload)`:** `send` with a timeout (up to 10 minutes, or none), redirects followed or handed back, certificates checked or not, and a proxy the extension may connect to. The body can instead be `multipart/form-data` parts or a file's bytes; Portix reads only files the user chose for the extension with a `File` button, at most 100 MB each.
- **`portix::extension::http::send-bytes(request, settings, payload)`:** `send-with`, with the answer's body as bytes (at most 10 MB), for an image or a file to keep as it came. Needs Portix 0.1.14.
- **`portix::extension::http::start(request, settings, payload)`**, **`answer(id, wait-ms)`** and **`cancel(id)`:** `send-bytes` without waiting. `start` gives an id at once and Portix sends the request while the extension goes on drawing and taking clicks; `answer` gives the answer once it has come, waiting up to `wait-ms` (at most 1000); `cancel` gives up on its answer, though the request may still reach the server. At most 8 at once, cancelled ones counted until they end. Needs Portix 0.1.18.
- **`portix::extension::http::send-over(request, settings, payload, version)`** and **`start-over(...)`:** `send-bytes` and `start` over a chosen HTTP version: `http1`, `http2` (agreed on in TLS for https://, spoken from the start for http://) or `http3` (QUIC, https:// only). `auto` takes HTTP/2 when the server agrees to it in TLS, else HTTP/1.1; `http3-fallback` tries HTTP/3 and falls back to `auto` when QUIC does not connect. HTTP/2 and HTTP/3 go direct, never through the settings' proxy (`auto` and `http3-fallback` then send HTTP/1.1). `answer-version()` says which version the last answer came over. Needs Portix 0.1.29.
- **`portix::extension::streams`:** connections that stay open. `open(url, headers)` starts a WebSocket (ws://, wss://) or reads an http(s) GET as server-sent events, and gives an id; `send(id, text)` sends on a WebSocket; `take(id, wait-ms)` gives what came since the last call ("open", "text", "binary", "event", "close", "error"), waiting up to a second for the first; `close(id)` ends it. Each needs a `network` capability for its address (ws:// counts as http://, wss:// as https://), and at most 8 are open at once. A view keeps reading with a `steps` node whose `next` takes again. Needs Portix 0.1.14. `take-nanos()` gives the nanoseconds since `open` of each message the last `take` gave, finer than their `at`; needs Portix 0.1.26.
- **`portix::extension::grpc`:** `call(request)` makes a gRPC call over HTTP/2 (h2c for http://, TLS for https://) to an address the extension may connect to: the method's path (`/package.Service/Method`), metadata, and each message as protobuf bytes; it waits until the server ends the call and gives the grpc-status, its message, the headers, the trailers and every message the server sent. The extension encodes and decodes the messages, for example with prost-reflect. Needs Portix 0.1.15. `took-nanos()` gives the nanoseconds the last `call` took, finer than its `millis`; needs Portix 0.1.26.
- **`portix::extension::ssh::profiles()` / `run(profile-id, command, args)`:** the SSH profiles the user allowed this extension to use (in the profile's settings, under Advanced), by id, name and group; and a command on one of them over Portix's SSH, as the profile connects (its saved password or key, its jump host). It needs an `ssh:exec` capability that allows the command and arguments, with the same patterns as `process:exec`; Portix quotes every argument for the server's shell. The extension never sees the address, user or password. A server whose host key is not trusted yet fails until the user confirms the key in Portix.
- **`portix::extension::ssh::run-all(profile-id, calls)`:** several commands on that server at once, up to 8 together, each allowed as `run` is; the answers in the order asked.

The available nodes are in [`src/ui.rs`](src/ui.rs): `column`, `row`, `text`, `button`, `file`, `save`, `form`, `pairs`, `select`, `choice`, `table`, `viewer`, `cards`, `steps`, `tabs`, `nav`, `tree`, `log`, `split`, `panes`, `aside`, `dialog`, `variables`, `web` and `empty`. A `file` node is a button that opens the system's file dialog; the chosen path comes back as the event value, or with `read` the file's text (at most 4 MB), and with `directory` it picks a folder, which the extension may then keep files in with `folders`. A `save` node is a button that opens the save dialog at `name` and writes `content` to the file chosen (with `base64`, the bytes `content` encodes); its name comes back as the event value. An `image` shows a PNG, JPEG, GIF, WebP, SVG or BMP from its bytes in base64, at most `height` tall. An `open` node is a button that writes `content` to a page of Portix's own named `name` (ending in .html) and opens it in the system's browser, as a preview. A `web` node draws a web page in the view from its `html`, scripts and all, as wide as the view and `height` tall (filling what is left when unset); `base` is the address its relative links and styles load from. Use one per view: two in one view share one webview. Where Portix cannot show one inline (Linux on Wayland) it says so instead, so put an `open` beside it (Portix 0.1.18). A `form` has text fields and a button; sending it gives the fields as a JSON object, and a `secret` field shows dots and is cleared once sent; with `reveal`, an eye in its box shows and hides what was typed. A field's `value` is the text it starts with (a different value later replaces what was typed), and a `multiline` field takes several lines; with `wrap` its long lines go on below rather than past the box's right edge, and with `code` it is drawn as code: a fixed-width font, line numbers and the cursor's line lit; `rows` sets the most lines it grows to before it scrolls (Portix 0.1.18). An `inline` form puts its fields and button in one row, like an address bar, and a form with `change` sends that event with its fields a moment after the user stops typing. `pairs` edits rows of a key and a value, each with an on/off box and a ×, plus an empty row that adds one; every change sends all the rows. A row with `secret` set gets a lock beside its ×: clicking it marks the row secret or not and sends the rows, and a secret row's value shows as dots with an eye to show it. Leave `secret` unset on every row for a table without locks. A `select` with `colors` shows each option in its own colour, in their order, and the chosen one in its colour too; with `search` its list has a search box however short it is (past 8 options it always has one). A `select` with `actions` lists rows under its options that do something rather than choose, each with a one-line `hint`: picking one sends its `id` with an empty value, or with `file` the text of a file picked in the system's dialog; its `note` stands in the open list while there are no options, saying how to get some (Portix 0.1.26). A `choice` shows a few short options side by side as radio buttons; picking one sends it. A `table` with `search` gets a search box that hides rows without the typed text, in Portix, with no event. A `table` with `checked` has a checkbox on each row, ticked for the ids listed: ticking one sends `<id>-check` with the row's id, and the box in the heading sends `<id>-check` with an empty value, for all rows or none. A `table` with `copy` holds details to read rather than rows to open: long text wraps, and clicking a cell copies its text, with no event. A `log` has a find bar (Cmd+F or Ctrl+F) that highlights and counts matches; with `follow`, Portix sends that event every 2 seconds while the log is on screen and keeps the newest lines in view. A `cards` grid shows cards like Portix's SSH profiles, with a search box when `search` is set; a click sends the card's id. `steps` shows a row of steps, each done, failed or waiting, with what it found. A `nav` lists links under headings, like a cluster explorer's sections; a click sends the link's id. A `log` can hold `lines` in place of `text`: each with a time, a level (like ERROR or WARN), a source and a status that colors it, drawn in columns; only the lines in view are drawn. `columns` names the time, level, source and message headings. An RFC 3339 time is shown in the user's local time with its day. Clicking a line copies it, and the find bar copies the whole log. A `variables` node draws nothing: with it, every text box on the page marks each `{{name}}`, a name it lists in the accent colour with its value shown while the pointer is over it (under its `scope`, such as Collection), and any other name in red; with `change` that value can be edited in place, and Enter or leaving the box sends the event with `{"key", "value"}`. A `viewer` shows text to read, such as an answer's body, with no buttons of its own: a scrollbar, a find bar that Cmd+F or Ctrl+F opens over it, and clicking or dragging across lines copies them; with `code` its lines have no alternate shading or edge mark (Portix 0.1.18). `tabs` is a strip of tabs like Portix's own: a click sends the tab's id; with `closable`, its × sends `<id>-close` with the tab's id; with `add`, a + at the end sends `<id>-add`; with `menu`, a right click on a tab offers those actions and sends `<id>-menu` with `{"item", "action"}`; with `find`, a button at the end opens a finder over the open tabs and the `closed` ones, sending `<id>` with the tab's id for an open one and `<id>-reopen` for a closed one. A `split` puts `side` in a narrow column at the left and `main` beside it. `panes` puts `left` and `right` side by side with a divider the user can drag; each scrolls on its own. With `below`, `right` goes under `left` and the divider drags up and down; with `movable`, a grip in the second pane's corner moves it: dragging it to the right or the bottom, or clicking it, sends that event with `right` or `below`, and the extension draws `below` to match. A `dialog` shows `children` over the page in a card `width` wide (640 by default), with `title` and a Close button; Close or Escape sends its `id` with an empty value, and the extension stops drawing it. An `aside` puts `side` in a panel at the right of `main`, as a request's code snippet sits, when `open`: dragging its left edge sizes it, and Portix keeps the width. Shut, a thin edge stays at the right; dragging it to the left opens the panel and dragging the panel's edge back to the right shuts it, each sending `toggle` with `open` or `shut`; the edge's tooltip names the panel's `tip`. With `icon`, the shut edge is a small button with that icon at its top instead, and a click opens the panel. A `tree` shows items in branches that open and close, each with an optional short `tag` (like GET) colored by its `tone`, or by `tag_color` when set; a click on a leaf sends its id, and the ⋯ on its line or a right click shows its `menu` of actions (the one picked comes back as `<id>-menu` with `{"item", "action"}`); `menu_icons` puts one of Portix's icons before each action, in the same order, and an action listed in `menu_folder` first opens the folder dialog and comes back with the chosen folder as `"path"`; an item with `editing` shows its label as a text field, name selected, for a rename: Enter sends `<id>-rename` with `{"item", "name"}` and Escape sends the old name; a branch with `opens` is sent like a leaf when its line is clicked, and only its caret opens and closes it, unless `folds` is set, when the click also opens or closes it; a `badge` shows short text at the line's right end, coloured by `badge_tone`; an item with `drag` can be dragged onto another line, which sends `<id>-move` with `{"item", "to"}`. A `tree` with `fold` sends that event with a branch's id when it is opened or closed, and shows each item open or shut as its `open` says, so the extension keeps which are open across moves and restarts (Portix 0.1.18); without it, Portix keeps that for as long as it runs. For a look of your own, build it from primitives instead: `box` (children in a row or a column; a `click` event with its `value`, a `copy` text Portix puts on the clipboard, a `tip`, and `keys` such as `cmd-f` or `escape` mapped to events while the focus is inside it; with `pick` set to `path`, `text` or `folder`, a click opens the file dialog and `click` carries the chosen path, text or folder, as a `file` does), `label` (text, with `marks` colouring byte ranges, as find marks matches), `icon` (one of Portix's icons by name, or `file:` and a file icon's name, such as `file:python`, for that logo in its own colours), `input` (a text field: `change` a moment after typing stops, `submit` on Enter) and `scroll` (children that scroll with a scrollbar; with `lazy` only the ones in view are drawn). Each takes a `style`: `direction`, `gap`, `padding_x`, `padding_y`, `align`, `justify`, `wrap`, `grow`, `width`, `height`, `full_width`, `full_height`, min and max sizes, `background`, `border`, `radius`, `text_color`, `text_size`, `bold`, `mono`, `hover`, `absolute` with `top`, `right`, `bottom` and `left`, and `float`, which draws it over the rest of the page, as a dropdown. Colours are theme tokens (`bg`, `surface`, `surface_card`, `surface_dark`, `border`, `text`, `muted`, `accent`, `amber`, `danger`, `selected`, `cyan`, `purple`), so a page follows light and dark; spacing stays within 0–64 px and sizes within 4096. The ready-made nodes above keep their look whatever primitives other extensions use. Portix refuses a tree that nests deeper than 24, has more than 5000 parts or is larger than 4 MB.

## Publish to the Store

The Store in Portix lists the extensions in [`portix-extensions`](https://github.com/chimeramutate/portix-extensions), the way Zed lists its own. To add yours there:

1. Make the package:

   ```sh
   portix-extension package my-theme --url https://github.com/you/my-theme/releases/download/v0.1.0/my-theme-0.1.0.tar.gz
   ```

   This writes `my-theme-0.1.0.tar.gz` and prints its entry: id, version, download URL, sha256 and size.
2. Upload the `.tar.gz` as a release file at that URL.
3. Open a pull request to `portix-extensions` that adds the entry to `extensions.json`.

Portix checks two things before it installs from the Store:

- the download's sha256 matches the entry;
- the archive holds only what an extension may contain. A link, a path outside the folder or an unknown file fails the install before anything is written.

## Limits

| Item | Limit |
|---|---|
| `extension.toml` | 64 KB |
| Each theme file | 256 KB |
| `extension.wasm` | 50 MB |
| `name` | 60 characters |
| `description` | 500 characters |
