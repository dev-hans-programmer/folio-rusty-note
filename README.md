# Folio

A quiet place for your thoughts. A native macOS notes app written in **Rust**, rendered by **GPUI**, with **SQLite FTS5** for local storage and search.

Folio has a warm paper palette, a three-pane workspace, serif document titles, Markdown reading mode, and a focus mode that gives the page the whole window. It runs without an account or a network connection.

## Open the app

Double-click **`dist/Folio.app`**. You can also drag it to your Applications folder. The bundle contains its executable and icons; it does not need Rust to run.

The current build targets **Apple Silicon, macOS 14 or newer**. It is signed locally for development, rather than notarized for public distribution.

## What works

- Create and edit notes with automatic saves, undo/redo, selection, and clipboard support.
- Switch between Markdown source and a selectable, formatted reading view.
- Search titles, content, and comma-separated tags. Search matches word prefixes and all the words you enter; an active search covers all live notebooks. Search inside Trash stays in Trash.
- Create notebooks, then click the notebook badge above a note to move it.
- Pin notes to keep them first in the list.
- Move notes to Trash and restore them. There is deliberately no permanent deletion action in this first version.
- Export an individual note to Markdown through the native macOS save dialog.
- Import one or more Markdown files, or merge another Folio SQLite database without replacing existing notes. Exact duplicates are skipped.
- Enter focus mode, view word/character counts, and browse the keyboard shortcuts with the sidebar help button.

A new library includes six editable example notes. They are only added when the database is first created.

| Shortcut | Action |
|---|---|
| `⌘N` | New note |
| `⌘K` | Search |
| `⌘E` | Toggle Write / Read |
| `⌘⇧F` | Toggle focus mode |
| `⌘⇧I` | Import Markdown or Folio database |
| `⌘⇧S` | Export Markdown |
| `⌘Q` | Quit |

## Develop

Xcode Command Line Tools are required (`xcode-select --install`). A project-local Rust toolchain is already installed under `.tools/` on this Mac; the scripts select it automatically and do not edit your shell configuration.

```sh
./scripts/run.sh                 # run the development build
./scripts/cargo.sh test --locked # persistence and search tests
./scripts/cargo.sh fmt --check
./scripts/cargo.sh clippy --all-targets --locked -- -D warnings
./scripts/bundle.sh              # optimized dist/Folio.app
./scripts/bundle.sh debug        # faster development app bundle
./scripts/run.sh --install-course # add the built-in Rust and Folio courses once
```

On another machine, use an existing Rust installation, or run `./scripts/bootstrap.sh` to install Rust into the project. Commit `Cargo.lock` with source changes to keep the dependency graph reproducible.

### Isolated libraries

```sh
./scripts/run.sh --data-dir ./work/test-library
./scripts/run.sh --data-dir ./work/test-library --check-db
```

The app stores notes at `~/Library/Application Support/Folio/notes.sqlite`. To back up the library, quit Folio and copy that directory. Save errors appear in the app; if a disk error occurs, keep the app open and export or copy your text before quitting.

## How it is built

| File | Responsibility |
|---|---|
| `src/main.rs` | App startup, note state, subscriptions, keyboard actions, save/export behavior |
| `src/ui.rs` | GPUI layout, styled controls, sidebar, list, editor, and dialogs |
| `src/store.rs` | SQLite schema, FTS triggers, note/notebook operations, and storage tests |
| `assets/welcome.md` | First-run welcome note |
| `scripts/bundle.sh` | Builds and signs the standalone `.app` |
| `scripts/icon.swift` | Generates the original macOS app icon |

`gpui-kit = 0.7.1` is the same GPUI facade used by the Rusty Teams repository discussed in this chat. The UI and app logic are Rust. GPUI draws the interface using Metal on macOS. There is no web UI or server. SQLite is bundled through `rusqlite`; `chrono` formats timestamps. Networking and Tokio are unnecessary for this local notes app. GPUI supplies the event loop and asynchronous native save dialog.

GPUI's full icon catalog is embedded in the executable. The `rust-embed` feature also embeds assets in debug builds, so a debug `.app` can run without reaching into the Cargo source directory.

This is a focused first version: one window, local notes, a light theme, and Markdown export. Cloud sync, attachments, rich text editing, Markdown import, and saved window/session preferences are future extensions.
