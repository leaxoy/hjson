# HJson

[中文](README.zh-CN.md)

HJson is a native JSON viewer and structure comparer built with Rust and Native Shell (NSH). It is designed for quickly opening JSON from a file, clipboard,
manual input, URL, or session history, then inspecting it as both formatted text
and a navigable tree.

All parsing, formatting, comparison, and history state stay local to the app.

## Features

- Open JSON from clipboard, files, URLs, manual input, sample data, or prior
  session imports.
- Open `.json` files from your file manager, including when HJson is already
  running on macOS. Multiple files open in separate tabs.
- View a document as formatted text, a structural tree, or both side by side.
- Use the global **Settings → Recursively expand JSON strings**
  switch (enabled by default) to decode valid JSON inside root or nested strings
  for doc and structural diff. Disable it to preserve literal string types;
  changes apply to open views and persist across restarts. Malformed strings stay
  unchanged. This includes JSON scalars such as `"123"`, `"true"`, and `"null"`.
  Original imports stay in history. Live editing remains literal until locked;
  copy/export uses displayed text. Extra decoding has depth, layer and work limits.
- Switch the document view between split, text-only, and tree-only modes from
  the pane toolbar.
- Filter the tree by keys or values, expand/collapse nodes, and keep tree
  selection linked to the raw text line.
- Copy keys, scalar values, subtrees, JSONPath / JSON Pointer / jq paths, or the
  full document from the tree context menu.
- Open any tree subtree in a new tab, including JSON strings that can be parsed
  into their own document.
- Show timestamp hints for time-like fields such as `created_time`,
  `updated_at`, `epoch`, and `timestamp`.
- Compare two JSON documents by JSONPath, ignoring object key order and aligning
  arrays by index.
- Tune language, appearance, JSON font, wrapping, line numbers, key sorting,
  and syntax themes in settings.
- Ship installable artifacts for macOS, Linux, and Windows from tagged releases.

## Open JSON by double-clicking

Set HJson as the default application for `.json` once:

- **macOS:** install the packaged `HJson.app` in Applications. Select a `.json`
  file in Finder, choose **Get Info → Open with → HJson → Change All**.
- **Linux:** install the `.deb`, then choose HJson as the default application
  for JSON in your file manager's file properties.
- **Windows:** extract the zip to a permanent folder. Right-click a `.json`
  file, choose **Open with → Choose another app**, select `hjson.exe`, and
  choose to always use it for `.json` files.

The macOS and Linux packages advertise only JSON. Other file types keep their
existing double-click behavior, including `.jsonc` and `.json5`.
You can also pass one or more `.json` paths directly, for example
`cargo run -- "path to/data.json" other.json`.

## Keyboard Shortcuts

On non-macOS platforms, use `Ctrl` where this table says `Cmd`.

| Shortcut | Action |
| --- | --- |
| `Cmd+T` | New import tab |
| `Cmd+D` | New comparison tab |
| `Cmd+O` | Open file |
| `Cmd+Shift+V` | Paste JSON from clipboard |
| `Cmd+W` | Close tab |
| `Cmd+Shift+H` | Toggle history sidebar |
| `Cmd+1` ... `Cmd+9` | Select tab |
| `Cmd+F` | Focus the document tree filter |
| `Cmd+Shift+E` | Expand the tree |
| `Cmd+Shift+C` | Collapse the tree |
| `Cmd+[` / `Cmd+]` | Move between diff changes |
| `Cmd+=` / `Cmd+-` / `Cmd+0` | Zoom in, zoom out, reset zoom |
| `Cmd+Ctrl+F` | Toggle fullscreen on macOS |
| `F11` | Toggle fullscreen on non-macOS platforms |

Within a document, `Tab` moves focus between text and tree panes. In the tree,
use arrow keys and `Enter` to navigate and expand nodes. In the raw text pane,
use arrow, page, home, and end keys to scroll.

## Development

Prerequisites:

- Rust stable toolchain.
- NSH native build dependencies (macOS 14+, GTK 4.14+ on Linux, Windows 10 1809+).

Run the app:

```sh
cargo run
# With the NSH CLI: nsh run
```

Translations use NSH's built-in `t!` and `set_locale`. Keep catalogs in
`locales/*.toml`; `build.rs` embeds them for Cargo runs and tests, and the
NSH CLI loads the same catalogs. The saved language keys remain `auto`, `en`
and `zh` (English by default); `auto` follows the device's preferred languages.

Liquid Glass is controlled once in Settings → Appearance (`liquid_glass`, off
by default). Shared chrome surfaces apply NSH's native glass with a blur fallback
on macOS; other desktop backends retain opaque surfaces. JSON editors, trees
and settings forms remain opaque. The settings window also stays nontransparent;
its navigation uses a stronger tint so document text cannot leak through the window.
The policy lives in the shared chrome module,
not in each button; switching it updates existing windows without remounting them.

### Component conventions

- Independent pages, panels and forms use `#[component]`; inputs are declared
  with `#[derive(Props)]`. Changing inputs use `Prop<T>`, while stable tab IDs
  and initial draft values use ordinary fields.
- Reusable presentation components expose events through `Scope` rather than
  accepting `HJsonApp`. `HomePage`, `HomeAction`, `ImportForm` and
  `FieldPickerPanel` follow this rule; `SettingRow` accepts a control slot.
- App containers read `HJsonApp` from root context. Each keyed tab provides
  its own `DocState` or `DiffState`. Models, async work and editor refs stay
  tab-owned; mounted components own their view effects and local controls.
  Inactive pages stay mounted, preserving editor identity and undo history.
- Keep layout helpers and typed base-control adapters as ordinary functions.
  For example, `chrome::icon_button` and `json_text::editor` deliberately
  preserve the underlying NSH control's complete builder API.

### Rust formatting

`rustfmt.toml` records the Rust 2024 style, four-space indentation, 100-column
width and Unix line endings. Use the project wrapper to format:

```sh
python3 scripts/format-rust.py
```

It adds blank lines only between Rust items (functions, types, `impl`/trait
members, and imports followed by other items), then runs stable `rustfmt`.
Attributes and doc comments stay attached to their item; function-body
statements and adjacent imports/module declarations stay compact. Generated
`.nsh` workspaces are excluded. The wrapper needs Python 3 and rustup with the
stable `rustfmt` component, with no Python packages to install. Plain
`cargo fmt` preserves the spacing but does not insert missing item separators.
Do not enable `blank_lines_lower_bound = 1`: it also separates body statements
and attributes. CI checks the wrapper on pushes and pull requests.

Check the project:

```sh
python3 scripts/test-format-rust.py
python3 scripts/format-rust.py --check
cargo check
cargo test
git diff --check
```

Build a release binary:

```sh
cargo build --release
```

## Releases

Pushing a `v*` tag runs the GitHub Actions release workflow and publishes
installers or archives for:

- macOS arm64 and x86_64
- Linux arm64 and x86_64
- Windows arm64 and x86_64

Manual workflow runs build and upload artifacts only; they do not publish a
GitHub release.
