use anyhow::{Context, Result};
use chrono::Local;
use rusqlite::{Connection, OpenFlags, params};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Note {
    pub id: i64,
    pub title: String,
    pub body: String,
    pub notebook: String,
    pub tags: String,
    pub pinned: bool,
    pub trashed: bool,
    pub updated: i64,
}
impl Note {
    pub fn display_title(&self) -> &str {
        if self.title.trim().is_empty() {
            "Untitled note"
        } else {
            &self.title
        }
    }
    pub fn excerpt(&self) -> String {
        self.body
            .lines()
            .filter(|s| !s.trim().is_empty())
            .map(|s| {
                s.trim_start_matches(['#', '>', '-', ' ', '*'])
                    .replace(['*', '`', '[', ']'], "")
            })
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            .take(110)
            .collect()
    }
    pub fn words(&self) -> usize {
        self.body.split_whitespace().count()
    }
}

pub struct Store {
    conn: Connection,
    pub path: PathBuf,
}

#[derive(Default, Debug, PartialEq, Eq)]
pub struct ImportSummary {
    pub imported: usize,
    pub skipped: usize,
}

impl ImportSummary {
    pub fn add(&mut self, other: Self) {
        self.imported += other.imported;
        self.skipped += other.skipped;
    }
}

fn markdown_parts(path: &Path, source: &str) -> (String, String) {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    if let Some(first_line_end) = source.find('\n') {
        let first = source[..first_line_end].trim_end_matches('\r');
        if let Some(title) = first.strip_prefix("# ").map(str::trim)
            && !title.is_empty()
        {
            return (
                title.to_owned(),
                source[first_line_end + 1..]
                    .trim_start_matches(['\r', '\n'])
                    .to_owned(),
            );
        }
    } else if let Some(title) = source.strip_prefix("# ").map(str::trim)
        && !title.is_empty()
    {
        return (title.to_owned(), String::new());
    }

    let title = path
        .file_stem()
        .and_then(|name| name.to_str())
        .filter(|name| !name.trim().is_empty())
        .unwrap_or("Imported note")
        .to_owned();
    (title, source.to_owned())
}

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path).context("Could not open the notes database")?;
        conn.busy_timeout(std::time::Duration::from_secs(3))?;
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;
            CREATE TABLE IF NOT EXISTS notebooks (name TEXT PRIMARY KEY);
            CREATE TABLE IF NOT EXISTS notes (
                id INTEGER PRIMARY KEY, title TEXT NOT NULL, body TEXT NOT NULL,
                notebook TEXT NOT NULL REFERENCES notebooks(name), tags TEXT NOT NULL DEFAULT '',
                pinned INTEGER NOT NULL DEFAULT 0, trashed INTEGER NOT NULL DEFAULT 0,
                updated INTEGER NOT NULL);
            CREATE VIRTUAL TABLE IF NOT EXISTS notes_fts USING fts5(title, body, tags, content='notes', content_rowid='id', tokenize='unicode61');
            CREATE TRIGGER IF NOT EXISTS notes_ai AFTER INSERT ON notes BEGIN
                INSERT INTO notes_fts(rowid,title,body,tags) VALUES(new.id,new.title,new.body,new.tags); END;
            CREATE TRIGGER IF NOT EXISTS notes_ad AFTER DELETE ON notes BEGIN
                INSERT INTO notes_fts(notes_fts,rowid,title,body,tags) VALUES('delete',old.id,old.title,old.body,old.tags); END;
            CREATE TRIGGER IF NOT EXISTS notes_au AFTER UPDATE ON notes BEGIN
                INSERT INTO notes_fts(notes_fts,rowid,title,body,tags) VALUES('delete',old.id,old.title,old.body,old.tags);
                INSERT INTO notes_fts(rowid,title,body,tags) VALUES(new.id,new.title,new.body,new.tags); END;
            PRAGMA user_version=1;")?;
        let store = Self {
            conn,
            path: path.to_owned(),
        };
        let initialized: bool =
            store
                .conn
                .query_row("SELECT EXISTS(SELECT 1 FROM notebooks)", [], |r| r.get(0))?;
        if !initialized {
            store.seed()?;
        }
        Ok(store)
    }
    pub fn notebooks(&self) -> Result<Vec<String>> {
        Ok(self
            .conn
            .prepare("SELECT name FROM notebooks ORDER BY name")?
            .query_map([], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?)
    }
    pub fn add_notebook(&self, name: &str) -> Result<()> {
        let name = name.trim();
        anyhow::ensure!(!name.is_empty(), "Give your notebook a name.");
        anyhow::ensure!(
            name.chars().count() <= 40,
            "Notebook names can have up to 40 characters."
        );
        self.conn
            .execute("INSERT INTO notebooks(name) VALUES(?)", [name])
            .context("A notebook with that name already exists")?;
        Ok(())
    }
    pub fn notes(&self) -> Result<Vec<Note>> {
        Ok(self.conn.prepare("SELECT id,title,body,notebook,tags,pinned,trashed,updated FROM notes ORDER BY pinned DESC,updated DESC,id DESC")?
            .query_map([], |r| Ok(Note { id:r.get(0)?,title:r.get(1)?,body:r.get(2)?,notebook:r.get(3)?,tags:r.get(4)?,pinned:r.get(5)?,trashed:r.get(6)?,updated:r.get(7)? }))?
            .collect::<rusqlite::Result<_>>()?)
    }
    pub fn search(&self, query: &str) -> Result<Vec<i64>> {
        // Quote every token so punctuation and FTS operators remain ordinary text.
        let expression = query
            .split_whitespace()
            .map(|s| format!("\"{}\"*", s.replace('"', "\"\"")))
            .collect::<Vec<_>>()
            .join(" AND ");
        if expression.is_empty() {
            return Ok(self.notes()?.into_iter().map(|n| n.id).collect());
        }
        Ok(self
            .conn
            .prepare("SELECT rowid FROM notes_fts WHERE notes_fts MATCH ? ORDER BY rank")?
            .query_map([expression], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?)
    }
    pub fn create(&self, notebook: &str) -> Result<Note> {
        let note = Note {
            id: 0,
            title: String::new(),
            body: String::new(),
            notebook: notebook.into(),
            tags: String::new(),
            pinned: false,
            trashed: false,
            updated: Local::now().timestamp_millis(),
        };
        self.conn.execute("INSERT INTO notes(title,body,notebook,tags,pinned,trashed,updated) VALUES(?,?,?,?,?,?,?)", params![note.title,note.body,note.notebook,note.tags,note.pinned,note.trashed,note.updated])?;
        Ok(Note {
            id: self.conn.last_insert_rowid(),
            ..note
        })
    }
    pub fn save(&self, note: &Note) -> Result<()> {
        self.conn.execute("UPDATE notes SET title=?,body=?,notebook=?,tags=?,pinned=?,trashed=?,updated=? WHERE id=?", params![note.title,note.body,note.notebook,note.tags,note.pinned,note.trashed,note.updated,note.id])?;
        Ok(())
    }

    fn insert_imported_note(&self, note: &Note) -> Result<bool> {
        self.conn.execute(
            "INSERT OR IGNORE INTO notebooks(name) VALUES(?)",
            [&note.notebook],
        )?;
        let exists: bool = self.conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM notes WHERE title=? AND body=? AND notebook=? AND tags=? AND pinned=? AND trashed=? AND updated=?)",
            params![
                note.title,
                note.body,
                note.notebook,
                note.tags,
                note.pinned,
                note.trashed,
                note.updated
            ],
            |row| row.get(0),
        )?;
        if exists {
            return Ok(false);
        }
        self.conn.execute(
            "INSERT INTO notes(title,body,notebook,tags,pinned,trashed,updated) VALUES(?,?,?,?,?,?,?)",
            params![
                note.title,
                note.body,
                note.notebook,
                note.tags,
                note.pinned,
                note.trashed,
                note.updated
            ],
        )?;
        Ok(true)
    }

    pub fn import_markdown(&self, path: &Path) -> Result<ImportSummary> {
        let source = std::fs::read_to_string(path)
            .with_context(|| format!("Could not read {}", path.display()))?;
        let (title, body) = markdown_parts(path, &source);
        let updated = std::fs::metadata(path)
            .and_then(|metadata| metadata.modified())
            .ok()
            .and_then(|modified| modified.duration_since(std::time::UNIX_EPOCH).ok())
            .and_then(|duration| i64::try_from(duration.as_millis()).ok())
            .unwrap_or_else(|| Local::now().timestamp_millis());
        let note = Note {
            id: 0,
            title,
            body,
            notebook: "Imported".into(),
            tags: "imported, markdown".into(),
            pinned: false,
            trashed: false,
            updated,
        };
        let imported = self.insert_imported_note(&note)? as usize;
        Ok(ImportSummary {
            imported,
            skipped: 1 - imported,
        })
    }

    pub fn import_database(&self, path: &Path) -> Result<ImportSummary> {
        let source = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
            .with_context(|| format!("Could not open {}", path.display()))?;
        let notebooks = source
            .prepare("SELECT name FROM notebooks ORDER BY name")
            .context("This is not a Folio database: the notebooks table is missing")?
            .query_map([], |row| row.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let notes = source
            .prepare(
                "SELECT id,title,body,notebook,tags,pinned,trashed,updated FROM notes ORDER BY id",
            )
            .context("This is not a Folio database: the notes table is missing or incompatible")?
            .query_map([], |row| {
                Ok(Note {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    body: row.get(2)?,
                    notebook: row.get(3)?,
                    tags: row.get(4)?,
                    pinned: row.get(5)?,
                    trashed: row.get(6)?,
                    updated: row.get(7)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        drop(source);

        self.conn.execute_batch("BEGIN IMMEDIATE")?;
        let result = (|| -> Result<ImportSummary> {
            for notebook in notebooks {
                self.conn.execute(
                    "INSERT OR IGNORE INTO notebooks(name) VALUES(?)",
                    [notebook],
                )?;
            }
            let mut summary = ImportSummary::default();
            for note in notes {
                if self.insert_imported_note(&note)? {
                    summary.imported += 1;
                } else {
                    summary.skipped += 1;
                }
            }
            Ok(summary)
        })();
        match result {
            Ok(summary) => {
                self.conn.execute_batch("COMMIT")?;
                Ok(summary)
            }
            Err(error) => {
                self.conn.execute_batch("ROLLBACK")?;
                Err(error)
            }
        }
    }

    pub fn install_course(&self, lessons: &[crate::course::CourseNote]) -> Result<usize> {
        self.conn.execute_batch("BEGIN IMMEDIATE")?;
        let result = (|| -> Result<usize> {
            let mut installed = 0;
            for lesson in lessons {
                self.conn.execute(
                    "INSERT OR IGNORE INTO notebooks(name) VALUES(?)",
                    [lesson.notebook],
                )?;
                let exists: bool = self.conn.query_row(
                    "SELECT EXISTS(SELECT 1 FROM notes WHERE notebook=? AND title=?)",
                    params![lesson.notebook, lesson.title],
                    |row| row.get(0),
                )?;
                if exists {
                    continue;
                }
                self.conn.execute(
                    "INSERT INTO notes(title,body,notebook,tags,pinned,trashed,updated) VALUES(?,?,?,?,0,0,?)",
                    params![
                        lesson.title,
                        lesson.body,
                        lesson.notebook,
                        lesson.tags,
                        1_797_000_000_000_i64 + lesson.order
                    ],
                )?;
                installed += 1;
            }
            Ok(installed)
        })();
        match result {
            Ok(installed) => {
                self.conn.execute_batch("COMMIT")?;
                Ok(installed)
            }
            Err(error) => {
                self.conn.execute_batch("ROLLBACK")?;
                Err(error)
            }
        }
    }
    fn seed(&self) -> Result<()> {
        self.conn.execute_batch("BEGIN IMMEDIATE")?;
        let result = (|| -> Result<()> {
            for name in ["Personal", "Studio", "Field notes"] {
                self.add_notebook(name)?;
            }
            let samples = [
                (
                    "A little room for big ideas",
                    "Personal",
                    "welcome, inspiration",
                    include_str!("../assets/welcome.md"),
                    true,
                ),
                (
                    "The art of paying attention",
                    "Field notes",
                    "observations, life",
                    "There is a difference between looking and noticing.\n\n## Small things worth keeping\n\n- The way the light falls across the desk at 4 pm\n- A sentence in a book that makes you stop\n- The first quiet hour before the city wakes\n\n> Attention is the beginning of devotion.\n\nTake a walk without a destination. Bring back one thing you noticed.",
                    true,
                ),
                (
                    "A calmer kind of workspace",
                    "Studio",
                    "design, ideas",
                    "## The feeling comes first\n\nA useful workspace should feel like a clear desk: everything you need, with space left to think.\n\n### Design principles\n\n1. Make the everyday things effortless.\n2. Choose warmth over decoration.\n3. Let the content lead.\n4. Leave room for a little personality.\n\n**Question:** What can we take away to make this better?",
                    false,
                ),
                (
                    "Weekend, unplanned",
                    "Personal",
                    "life",
                    "## A few possibilities\n\n- [ ] Find a new neighborhood café\n- [ ] Read a chapter in the park\n- [x] Leave the calendar a little empty\n- [ ] Cook something that takes all afternoon\n\nNo need to do all of it. A good weekend has room to change its mind.",
                    false,
                ),
                (
                    "Things I want to learn",
                    "Field notes",
                    "learning, rust",
                    "## Follow the curiosity\n\n- How a native app draws its first frame\n- Rust ownership, one small project at a time\n- Why some tools feel so good to use\n\n```rust\nfn main() {\n    println!(\"Make something you want to use.\");\n}\n```\n\nThe best way to learn is to make something real.",
                    false,
                ),
                (
                    "An idea worth returning to",
                    "Studio",
                    "ideas",
                    "Build a small collection of things that make ordinary days better.\n\nNot everything needs to become a project. Some ideas just need a place to live until their time comes.\n\n## Next time\n\nCome back with fresh eyes. Ask a smaller question.",
                    false,
                ),
            ];
            for (i, (title, notebook, tags, body, pinned)) in samples.iter().enumerate() {
                let mut n = self.create(notebook)?;
                n.title = (*title).into();
                n.body = (*body).into();
                n.tags = (*tags).into();
                n.pinned = *pinned;
                n.updated -= i as i64 * 3_600_000;
                self.save(&n)?;
            }
            Ok(())
        })();
        match result {
            Ok(()) => {
                self.conn.execute_batch("COMMIT")?;
                Ok(())
            }
            Err(e) => {
                self.conn.execute_batch("ROLLBACK")?;
                Err(e)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn store() -> Store {
        Store::open(Path::new(":memory:")).unwrap()
    }
    #[test]
    fn search_tracks_edits_unicode_and_punctuation() {
        let s = store();
        let mut n = s.create("Personal").unwrap();
        n.title = "Café architecture".into();
        n.body = "SQLite ownership notes".into();
        n.tags = "systems".into();
        s.save(&n).unwrap();
        assert!(s.search("café arch").unwrap().contains(&n.id));
        assert!(s.search("systems").unwrap().contains(&n.id));
        n.body = "A completely different thought".into();
        s.save(&n).unwrap();
        assert!(!s.search("SQLite ownership").unwrap().contains(&n.id));
        for query in ["\"", "()", "AND", "rust*", "hello:world", "🤔"] {
            assert!(s.search(query).is_ok(), "{query}");
        }
    }
    #[test]
    fn persistence_trash_and_notebooks() {
        let path = std::env::temp_dir().join(format!("folio-test-{}.sqlite", std::process::id()));
        {
            let s = Store::open(&path).unwrap();
            s.add_notebook("Research").unwrap();
            assert!(s.add_notebook("Research").is_err());
            assert!(s.add_notebook(" ").is_err());
            let mut n = s.create("Research").unwrap();
            n.title = "Keep me".into();
            n.trashed = true;
            n.pinned = true;
            s.save(&n).unwrap();
        }
        {
            let s = Store::open(&path).unwrap();
            let n = s
                .notes()
                .unwrap()
                .into_iter()
                .find(|n| n.title == "Keep me")
                .unwrap();
            assert!(n.trashed && n.pinned);
            assert_eq!(n.notebook, "Research");
        }
        let _ = std::fs::remove_file(path);
    }
    #[test]
    fn empty_library_stays_empty_after_restart() {
        let s = store();
        s.conn.execute("DELETE FROM notes", []).unwrap();
        assert!(s.notes().unwrap().is_empty());
        assert!(!s.notebooks().unwrap().is_empty());
    }

    #[test]
    fn markdown_import_uses_heading_or_filename() {
        let path = Path::new("my-note.md");
        assert_eq!(
            markdown_parts(path, "# A title\n\nBody text\n"),
            ("A title".into(), "Body text\n".into())
        );
        assert_eq!(
            markdown_parts(path, "Body without a heading"),
            ("my-note".into(), "Body without a heading".into())
        );
    }

    #[test]
    fn database_import_merges_and_skips_exact_duplicates() {
        let path = std::env::temp_dir().join(format!(
            "folio-import-test-{}-{}.sqlite",
            std::process::id(),
            Local::now().timestamp_nanos_opt().unwrap_or_default()
        ));
        {
            let source = Store::open(&path).unwrap();
            source.conn.execute("DELETE FROM notes", []).unwrap();
            source.conn.execute("DELETE FROM notebooks", []).unwrap();
            source.add_notebook("Transferred").unwrap();
            let mut note = source.create("Transferred").unwrap();
            note.title = "From another Mac".into();
            note.body = "This should be merged safely.".into();
            note.tags = "transfer".into();
            source.save(&note).unwrap();
        }

        let destination = store();
        let first = destination.import_database(&path).unwrap();
        assert_eq!(first.imported, 1);
        assert_eq!(first.skipped, 0);
        let second = destination.import_database(&path).unwrap();
        assert_eq!(second.imported, 0);
        assert_eq!(second.skipped, 1);
        assert!(
            destination
                .notes()
                .unwrap()
                .iter()
                .any(|note| note.title == "From another Mac")
        );
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn course_install_is_complete_ordered_and_idempotent() {
        let s = store();
        let expected = crate::course::COURSE_NOTES.len();
        assert_eq!(
            s.install_course(crate::course::COURSE_NOTES).unwrap(),
            expected
        );
        assert_eq!(s.install_course(crate::course::COURSE_NOTES).unwrap(), 0);

        let notes = s.notes().unwrap();
        let rust: Vec<_> = notes
            .iter()
            .filter(|note| note.notebook == "rust-notebook")
            .collect();
        let app: Vec<_> = notes
            .iter()
            .filter(|note| note.notebook == "note-taking-app")
            .collect();
        let advanced: Vec<_> = notes
            .iter()
            .filter(|note| note.notebook == "advanced-rust-notebook")
            .collect();

        assert_eq!(rust.len(), 16);
        assert_eq!(app.len(), 13);
        assert_eq!(advanced.len(), 8);
        assert!(rust.first().unwrap().title.starts_with("00."));
        assert!(rust.last().unwrap().title.starts_with("15."));
        assert!(app.first().unwrap().title.starts_with("00."));
        assert!(app.last().unwrap().title.starts_with("12."));
        assert!(advanced.first().unwrap().title.starts_with("00."));
        assert!(advanced.last().unwrap().title.starts_with("07."));
    }
}
