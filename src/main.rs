mod course;
mod store;
mod ui;

use chrono::{DateTime, Local};
use gpui_kit::assets::IconName as Glyph;
use gpui_kit::component::{
    Disableable, Icon, Sizable, Theme, ThemeMode,
    button::{Button, ButtonVariants},
    input::{Input, InputEvent, InputState, Textarea, TextareaState},
    text::{TextView, TextViewStyle},
};
use gpui_kit::{prelude::*, *};
use std::path::PathBuf;
use store::{ImportSummary, Note, Store};

const INK: u32 = 0x303b35;
const MUTED: u32 = 0x8a9088;
const GREEN: u32 = 0x34745b;
const LINE: u32 = 0xe8eae3;
const PAPER: u32 = 0xfffefa;
const SIDE: u32 = 0xf0f1eb;

actions!(
    folio,
    [
        NewNote,
        FindNote,
        ToggleRead,
        ToggleFocus,
        ImportFiles,
        ExportNote,
        Quit
    ]
);

#[derive(Clone, PartialEq)]
enum Filter {
    All,
    Pinned,
    Notebook(String),
    Trash,
}
impl Filter {
    fn title(&self) -> &str {
        match self {
            Self::All => "All notes",
            Self::Pinned => "Pinned notes",
            Self::Notebook(n) => n,
            Self::Trash => "Trash",
        }
    }
}

struct Folio {
    store: Store,
    notes: Vec<Note>,
    notebooks: Vec<String>,
    selected: Option<i64>,
    filter: Filter,
    search_ids: Option<Vec<i64>>,
    search: Entity<InputState>,
    title: Entity<InputState>,
    body: Entity<TextareaState>,
    tags: Entity<InputState>,
    notebook_name: Entity<InputState>,
    read_mode: bool,
    focus_mode: bool,
    new_notebook: bool,
    moving: bool,
    help: bool,
    status: Option<String>,
    error: Option<String>,
    focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

impl Folio {
    fn new(store: Store, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let notes = store.notes().expect("Could not read notes");
        let notebooks = store.notebooks().expect("Could not read notebooks");
        let selected = notes.iter().find(|n| !n.trashed).map(|n| n.id);
        let current = notes.iter().find(|n| Some(n.id) == selected);
        let title = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Untitled note")
                .default_value(current.map(|n| n.title.clone()).unwrap_or_default())
        });
        let body = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(18, 10000)
                .placeholder("Let a thought find its way onto the page…")
                .default_value(current.map(|n| n.body.clone()).unwrap_or_default())
        });
        let tags = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Add tags, separated by commas")
                .default_value(current.map(|n| n.tags.clone()).unwrap_or_default())
        });
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Search your notes…"));
        let notebook_name =
            cx.new(|cx| InputState::new(window, cx).placeholder("e.g. A new chapter"));
        let mut subs = Vec::new();
        subs.push(cx.subscribe_in(&title, window, |this, _, ev, _, cx| {
            if matches!(ev, InputEvent::Change) {
                this.persist(cx);
            }
        }));
        subs.push(cx.subscribe_in(&body, window, |this, _, ev, _, cx| {
            if matches!(ev, InputEvent::Change) {
                this.persist(cx);
            }
        }));
        subs.push(cx.subscribe_in(&tags, window, |this, _, ev, _, cx| {
            if matches!(ev, InputEvent::Change) {
                this.persist(cx);
            }
        }));
        subs.push(cx.subscribe_in(&search, window, |this, _, ev, window, cx| {
            if matches!(ev, InputEvent::Change) {
                this.update_search(cx);
                let ids = this.visible_ids();
                if !ids.contains(&this.selected.unwrap_or(-1)) {
                    this.select(ids.first().copied(), window, cx);
                }
                cx.notify();
            }
        }));
        subs.push(
            cx.subscribe_in(&notebook_name, window, |this, _, ev, window, cx| {
                if matches!(ev, InputEvent::PressEnter { .. }) {
                    this.create_notebook(window, cx);
                }
            }),
        );
        Self {
            store,
            notes,
            notebooks,
            selected,
            filter: Filter::All,
            search_ids: None,
            search,
            title,
            body,
            tags,
            notebook_name,
            read_mode: true,
            focus_mode: false,
            new_notebook: false,
            moving: false,
            help: false,
            status: None,
            error: None,
            focus: cx.focus_handle(),
            _subscriptions: subs,
        }
    }
    fn current(&self) -> Option<&Note> {
        self.notes.iter().find(|n| Some(n.id) == self.selected)
    }
    fn visible_ids(&self) -> Vec<i64> {
        let mut notes: Vec<_> = self
            .notes
            .iter()
            .filter(|n| {
                let scope = match &self.filter {
                    Filter::Trash => n.trashed,
                    _ if n.trashed => false,
                    _ if self.search_ids.is_some() => true,
                    Filter::All => true,
                    Filter::Pinned => n.pinned,
                    Filter::Notebook(name) => &n.notebook == name,
                };
                scope
                    && self
                        .search_ids
                        .as_ref()
                        .is_none_or(|ids| ids.contains(&n.id))
            })
            .collect();
        notes.sort_by(|a, b| {
            b.pinned
                .cmp(&a.pinned)
                .then(b.updated.cmp(&a.updated))
                .then(b.id.cmp(&a.id))
        });
        notes.into_iter().map(|n| n.id).collect()
    }
    fn update_search(&mut self, cx: &App) {
        let q = self.search.read(cx).value().to_string();
        self.search_ids = if q.trim().is_empty() {
            None
        } else {
            match self.store.search(&q) {
                Ok(ids) => Some(ids),
                Err(e) => {
                    self.error = Some(format!("Search failed: {e}"));
                    Some(vec![])
                }
            }
        };
    }
    fn persist(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.selected else { return };
        let Some(note) = self.notes.iter_mut().find(|n| n.id == id) else {
            return;
        };
        note.title = self.title.read(cx).value().to_string();
        note.body = self.body.read(cx).value().to_string();
        note.tags = self.tags.read(cx).value().to_string();
        note.updated = Local::now().timestamp_millis();
        match self.store.save(note) {
            Ok(()) => {
                self.error = None;
                self.status = None;
            }
            Err(e) => {
                self.error = Some(format!(
                    "Not saved: {e}. Your text is still open; copy it before closing."
                ))
            }
        }
        self.update_search(cx);
        cx.notify();
    }
    fn select(&mut self, id: Option<i64>, window: &mut Window, cx: &mut Context<Self>) {
        self.selected = id;
        self.moving = false;
        self.status = None;
        let n = self.current().cloned();
        self.title.update(cx, |s, cx| {
            s.set_value(
                n.as_ref().map(|n| n.title.clone()).unwrap_or_default(),
                window,
                cx,
            )
        });
        self.body.update(cx, |s, cx| {
            s.set_value(
                n.as_ref().map(|n| n.body.clone()).unwrap_or_default(),
                window,
                cx,
            )
        });
        self.tags.update(cx, |s, cx| {
            s.set_value(
                n.as_ref().map(|n| n.tags.clone()).unwrap_or_default(),
                window,
                cx,
            )
        });
        cx.notify();
    }
    fn navigate(&mut self, filter: Filter, window: &mut Window, cx: &mut Context<Self>) {
        self.filter = filter;
        self.search_ids = None;
        self.search.update(cx, |s, cx| s.set_value("", window, cx));
        self.notes
            .sort_by(|a, b| b.pinned.cmp(&a.pinned).then(b.updated.cmp(&a.updated)));
        let ids = self.visible_ids();
        self.select(ids.first().copied(), window, cx);
        self.focus.focus(window, cx);
    }
    fn new_note(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let notebook = match &self.filter {
            Filter::Notebook(n) => n.clone(),
            _ => "Personal".into(),
        };
        match self.store.create(&notebook) {
            Ok(note) => {
                let id = note.id;
                self.notes.insert(0, note);
                self.filter = Filter::Notebook(notebook);
                self.search_ids = None;
                self.search.update(cx, |s, cx| s.set_value("", window, cx));
                self.select(Some(id), window, cx);
                self.read_mode = false;
                self.title.update(cx, |s, cx| s.focus(window, cx));
            }
            Err(e) => {
                self.error = Some(format!("Could not create note: {e}"));
                cx.notify();
            }
        }
    }
    fn mutate(&mut self, change: impl FnOnce(&mut Note), cx: &mut Context<Self>) {
        if let Some(note) = self.notes.iter_mut().find(|n| Some(n.id) == self.selected) {
            let before = note.clone();
            change(note);
            if let Err(e) = self.store.save(note) {
                *note = before;
                self.error = Some(format!("Could not save change: {e}"));
            }
        }
        cx.notify();
    }
    fn toggle_trash(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.mutate(|n| n.trashed = !n.trashed, cx);
        let ids = self.visible_ids();
        self.select(ids.first().copied(), window, cx);
        self.focus.focus(window, cx);
    }
    fn create_notebook(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.notebook_name.read(cx).value().trim().to_owned();
        match self.store.add_notebook(&name) {
            Ok(()) => {
                self.notebooks.push(name.clone());
                self.notebooks.sort();
                self.new_notebook = false;
                self.error = None;
                self.navigate(Filter::Notebook(name), window, cx);
            }
            Err(e) => {
                self.error = Some(e.to_string());
                cx.notify();
            }
        }
    }
    fn toggle_read(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.read_mode = !self.read_mode;
        if !self.read_mode {
            self.body.update(cx, |s, cx| s.focus(window, cx));
        } else {
            self.focus.focus(window, cx);
        }
        cx.notify();
    }
    fn find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus_mode = false;
        if self.filter == Filter::Trash {
            self.navigate(Filter::All, window, cx);
        }
        self.search.update(cx, |s, cx| s.focus(window, cx));
        cx.notify();
    }
    fn export(&mut self, cx: &mut Context<Self>) {
        let Some(note) = self.current().cloned() else {
            return;
        };
        let filename = format!(
            "{}.md",
            note.display_title()
                .chars()
                .map(|c| if c == '/' || c == ':' { '-' } else { c })
                .collect::<String>()
        );
        let dir = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_default()
            .join("Documents");
        let receiver = cx.prompt_for_new_path(&dir, Some(&filename));
        cx.spawn(async move |this, cx| match receiver.await {
            Ok(Ok(Some(path))) => {
                let content = format!("# {}\n\n{}\n", note.display_title(), note.body);
                let result = cx
                    .background_executor()
                    .spawn(async move { std::fs::write(&path, content) })
                    .await;
                let _ = this.update(cx, |this, cx| {
                    match result {
                        Ok(()) => this.status = Some("Markdown exported".into()),
                        Err(e) => this.error = Some(format!("Export failed: {e}")),
                    };
                    cx.notify();
                });
            }
            Ok(Ok(None)) => {}
            _ => {
                let _ = this.update(cx, |this, cx| {
                    this.error = Some("Could not open the save dialog.".into());
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn import_paths(&mut self, paths: &[PathBuf]) -> anyhow::Result<ImportSummary> {
        let kinds = paths
            .iter()
            .map(|path| {
                let extension = path
                    .extension()
                    .and_then(|extension| extension.to_str())
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                match extension.as_str() {
                    "md" | "markdown" => Ok((path, false)),
                    "sqlite" | "sqlite3" | "db" => Ok((path, true)),
                    _ => anyhow::bail!(
                        "{} is not supported. Choose Markdown or a Folio SQLite database.",
                        path.display()
                    ),
                }
            })
            .collect::<anyhow::Result<Vec<_>>>()?;

        let mut summary = ImportSummary::default();
        for (path, is_database) in kinds {
            let imported = if is_database {
                self.store.import_database(path)?
            } else {
                self.store.import_markdown(path)?
            };
            summary.add(imported);
        }
        self.notes = self.store.notes()?;
        self.notebooks = self.store.notebooks()?;
        Ok(summary)
    }

    fn import(&mut self, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Import".into()),
        });
        cx.spawn(async move |this, cx| match receiver.await {
            Ok(Ok(Some(paths))) => {
                let _ = this.update(cx, |this, cx| {
                    match this.import_paths(&paths) {
                        Ok(summary) => {
                            this.error = None;
                            this.status = Some(if summary.skipped == 0 {
                                format!("Imported {} note(s)", summary.imported)
                            } else {
                                format!(
                                    "Imported {} note(s); skipped {} duplicate(s)",
                                    summary.imported, summary.skipped
                                )
                            });
                            this.update_search(cx);
                        }
                        Err(error) => this.error = Some(format!("Import failed: {error}")),
                    }
                    cx.notify();
                });
            }
            Ok(Ok(None)) => {}
            _ => {
                let _ = this.update(cx, |this, cx| {
                    this.error = Some("Could not open the import dialog.".into());
                    cx.notify();
                });
            }
        })
        .detach();
    }
}

fn date_short(ms: i64) -> String {
    DateTime::from_timestamp_millis(ms)
        .map(|t| t.with_timezone(&Local).format("%b %-d").to_string())
        .unwrap_or_default()
}
fn date_long(ms: i64) -> String {
    DateTime::from_timestamp_millis(ms)
        .map(|t| {
            t.with_timezone(&Local)
                .format("Edited %B %-d, %Y")
                .to_string()
        })
        .unwrap_or_default()
}
fn notebook_color(name: &str) -> u32 {
    match name {
        "Personal" => 0xb79d79,
        "Studio" => 0x829bba,
        "Field notes" => 0x8b9e6c,
        _ => 0xa48cae,
    }
}
fn main() -> anyhow::Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let data_dir = if let Some(i) = args.iter().position(|a| a == "--data-dir") {
        PathBuf::from(
            args.get(i + 1)
                .ok_or_else(|| anyhow::anyhow!("--data-dir requires a path"))?,
        )
    } else {
        PathBuf::from(std::env::var_os("HOME").ok_or_else(|| anyhow::anyhow!("HOME is not set"))?)
            .join("Library/Application Support/Folio")
    };
    let store = Store::open(&data_dir.join("notes.sqlite"))?;
    if args.iter().any(|a| a == "--install-course") {
        let installed = store.install_course(course::COURSE_NOTES)?;
        println!("Installed {installed} Folio course notes.");
        return Ok(());
    }
    if args.iter().any(|a| a == "--check-db") {
        println!(
            "Folio: {} notes, {} notebooks. Database: {}",
            store.notes()?.len(),
            store.notebooks()?.len(),
            store.path.display()
        );
        return Ok(());
    }
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(move |cx| {
            gpui_kit::init(cx);
            Theme::change(ThemeMode::Light, None, cx);
            {
                let t = Theme::global_mut(cx);
                t.font_size = px(14.);
                t.colors.background = rgb(PAPER).into();
                t.colors.foreground = rgb(INK).into();
                t.colors.primary = rgb(GREEN).into();
                t.colors.primary_foreground = rgb(0xffffff).into();
                t.focus_ring = false;
            }
            Theme::sync_base(cx);
            cx.on_action(|_: &Quit, cx| cx.quit());
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
            cx.bind_keys([
                KeyBinding::new("cmd-n", NewNote, None),
                KeyBinding::new("cmd-k", FindNote, None),
                KeyBinding::new("cmd-e", ToggleRead, None),
                KeyBinding::new("cmd-shift-f", ToggleFocus, None),
                KeyBinding::new("cmd-shift-i", ImportFiles, None),
                KeyBinding::new("cmd-shift-s", ExportNote, None),
                KeyBinding::new("cmd-q", Quit, None),
            ]);
            use gpui_kit::component::input::{Copy, Cut, Paste, Redo, SelectAll, Undo};
            cx.set_menus(vec![
                Menu::new("Folio").items([
                    MenuItem::action("New Note", NewNote),
                    MenuItem::action("Find Note", FindNote),
                    MenuItem::action("Import Markdown or Database…", ImportFiles),
                    MenuItem::separator(),
                    MenuItem::action("Quit Folio", Quit),
                ]),
                Menu::new("Edit").items([
                    MenuItem::action("Undo", Undo),
                    MenuItem::action("Redo", Redo),
                    MenuItem::separator(),
                    MenuItem::action("Cut", Cut),
                    MenuItem::action("Copy", Copy),
                    MenuItem::action("Paste", Paste),
                    MenuItem::action("Select All", SelectAll),
                ]),
                Menu::new("View").items([
                    MenuItem::action("Write / Read", ToggleRead),
                    MenuItem::action("Focus Mode", ToggleFocus),
                    MenuItem::action("Import Markdown or Database…", ImportFiles),
                    MenuItem::action("Export Markdown…", ExportNote),
                ]),
            ]);
            let bounds = Bounds::centered(None, size(px(1320.), px(880.)), cx);
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(size(px(1050.), px(680.))),
                    titlebar: Some(TitlebarOptions {
                        title: Some("Folio".into()),
                        appears_transparent: true,
                        traffic_light_position: Some(point(px(14.), px(8.))),
                    }),
                    ..Default::default()
                },
                cx,
                move |window, cx| {
                    let view = cx.new(|cx| Folio::new(store, window, cx));
                    view.update(cx, |this, cx| this.focus.focus(window, cx));
                    view
                },
            )
            .expect("Could not open the Folio window");
            cx.activate(true);
        });
    Ok(())
}
