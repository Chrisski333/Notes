// SPDX-License-Identifier: GPL-3.0-or-later

//! Persistence layer based on an embedded SQLite database.
//!
//! Why SQLite?
//! * a single file per user, crash safe thanks to write-ahead logging (WAL),
//! * fast even with tens of thousands of pages,
//! * built-in full text search (FTS5) with ranking and snippets,
//! * compiled into the binary (`bundled` feature), so it behaves identically
//!   on Android, iOS, Linux, macOS and Windows.
//!
//! All SQL statements use bound parameters (`?1`, `?2`, ...). User input is
//! never concatenated into SQL, which rules out SQL injection.
//!
//! Schema changes are handled by [`Store::migrate`], which upgrades the
//! database step by step based on SQLite's `user_version` pragma.

use std::path::Path;

use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::error::{Error, Result};
use crate::model::*;
use crate::sanitize::{html_to_text, preview, sanitize_html};

/// Maximum length (characters) of list previews.
const PREVIEW_LEN: usize = 140;
/// Maximum length of titles; longer titles are rejected.
const MAX_TITLE_LEN: usize = 512;
/// Pages in "Recently Deleted" are purged after this many days.
pub const TRASH_RETENTION_DAYS: i64 = 30;

/// Ordered list of migrations. Index `n` upgrades from version `n` to `n+1`.
/// Never edit an existing entry - always append a new one.
const MIGRATIONS: &[&str] = &[
    // Version 1: initial schema.
    r#"
    CREATE TABLE notebooks (
        id          TEXT PRIMARY KEY,
        title       TEXT NOT NULL,
        color       TEXT NOT NULL,
        position    INTEGER NOT NULL,
        created_at  INTEGER NOT NULL,
        updated_at  INTEGER NOT NULL
    );
    CREATE TABLE sections (
        id          TEXT PRIMARY KEY,
        notebook_id TEXT NOT NULL REFERENCES notebooks(id) ON DELETE CASCADE,
        title       TEXT NOT NULL,
        color       TEXT NOT NULL,
        position    INTEGER NOT NULL,
        created_at  INTEGER NOT NULL,
        updated_at  INTEGER NOT NULL
    );
    CREATE INDEX sections_notebook ON sections(notebook_id, position);
    CREATE TABLE pages (
        id          TEXT PRIMARY KEY,
        section_id  TEXT NOT NULL REFERENCES sections(id) ON DELETE CASCADE,
        title       TEXT NOT NULL,
        content     TEXT NOT NULL,
        plain_text  TEXT NOT NULL,
        pinned      INTEGER NOT NULL DEFAULT 0,
        position    INTEGER NOT NULL,
        created_at  INTEGER NOT NULL,
        updated_at  INTEGER NOT NULL,
        deleted_at  INTEGER
    );
    CREATE INDEX pages_section ON pages(section_id, deleted_at);
    CREATE INDEX pages_updated ON pages(updated_at DESC);
    CREATE TABLE tags (
        name        TEXT PRIMARY KEY COLLATE NOCASE
    );
    CREATE TABLE page_tags (
        page_id     TEXT NOT NULL REFERENCES pages(id) ON DELETE CASCADE,
        tag         TEXT NOT NULL REFERENCES tags(name) ON DELETE CASCADE,
        PRIMARY KEY (page_id, tag)
    );
    -- Full text index. It is an "external content" table that mirrors
    -- pages(title, plain_text); the triggers below keep it in sync.
    CREATE VIRTUAL TABLE pages_fts USING fts5(
        title, plain_text,
        content='pages', content_rowid='rowid',
        tokenize='unicode61 remove_diacritics 2'
    );
    CREATE TRIGGER pages_ai AFTER INSERT ON pages BEGIN
        INSERT INTO pages_fts(rowid, title, plain_text) VALUES (new.rowid, new.title, new.plain_text);
    END;
    CREATE TRIGGER pages_ad AFTER DELETE ON pages BEGIN
        INSERT INTO pages_fts(pages_fts, rowid, title, plain_text) VALUES ('delete', old.rowid, old.title, old.plain_text);
    END;
    CREATE TRIGGER pages_au AFTER UPDATE OF title, plain_text ON pages BEGIN
        INSERT INTO pages_fts(pages_fts, rowid, title, plain_text) VALUES ('delete', old.rowid, old.title, old.plain_text);
        INSERT INTO pages_fts(rowid, title, plain_text) VALUES (new.rowid, new.title, new.plain_text);
    END;
    "#,
    // Version 2: key/value table for user preferences (e.g. the language).
    r#"
    CREATE TABLE settings (
        key         TEXT PRIMARY KEY,
        value       TEXT NOT NULL
    );
    "#,
];

/// Handle to the notes database.
///
/// A `Store` owns one SQLite connection. It is `Send` but not `Sync`; the
/// application shell wraps it in a `Mutex` so that commands are serialised.
pub struct Store {
    conn: Connection,
}

impl Store {
    /// Opens (or creates) the database at `path` and applies migrations.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        if let Some(dir) = path.as_ref().parent() {
            std::fs::create_dir_all(dir)?;
        }
        Self::init(Connection::open(path)?)
    }

    /// Opens a temporary in-memory database (used by tests).
    pub fn open_in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    /// Configures the connection and runs pending migrations.
    fn init(conn: Connection) -> Result<Self> {
        // WAL: readers never block writers, and the file survives crashes.
        // foreign_keys: enables the ON DELETE CASCADE rules of the schema.
        // secure_delete: overwrite deleted content so it cannot be recovered
        // from the database file.
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA foreign_keys = ON;
             PRAGMA secure_delete = ON;",
        )?;
        let mut store = Store { conn };
        store.migrate()?;
        Ok(store)
    }

    /// Upgrades the schema to the newest version inside one transaction.
    fn migrate(&mut self) -> Result<()> {
        let version: i64 = self.conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        let version = usize::try_from(version).unwrap_or(0);
        if version >= MIGRATIONS.len() {
            return Ok(());
        }
        let tx = self.conn.transaction()?;
        for sql in &MIGRATIONS[version..] {
            tx.execute_batch(sql)?;
        }
        // `user_version` cannot be bound as a parameter; the value is a
        // trusted constant, not user input.
        tx.execute_batch(&format!("PRAGMA user_version = {}", MIGRATIONS.len()))?;
        tx.commit()?;
        Ok(())
    }

    /// Creates a welcome notebook on the very first start, so new users do
    /// not face an empty window. Returns `true` if content was created.
    ///
    /// `language` is an ISO 639-1 code (`"en"`, `"de"`, `"fr"`, `"nl"`) chosen
    /// by the user interface from the system settings; unknown codes fall
    /// back to English. The texts are compile-time constants and are run
    /// through the normal sanitiser like any other content.
    pub fn ensure_initial_content(&mut self, language: &str) -> Result<bool> {
        let count: i64 = self.conn.query_row("SELECT COUNT(*) FROM notebooks", [], |r| r.get(0))?;
        if count > 0 {
            return Ok(false);
        }
        let w = WelcomeTexts::for_language(language);
        let nb = self.create_notebook(w.notebook, None)?;
        let sec = self.create_section(&nb.id, w.section, None)?;
        let page = self.create_page(&sec.id, w.title)?;
        let items: String = w.items.iter().map(|i| format!("<li>{i}</li>")).collect();
        self.update_page(
            &page.id,
            PageUpdate {
                content: Some(format!("<p>{}</p><ul class=\"checklist\">{items}</ul>", w.intro)),
                ..Default::default()
            },
        )?;
        Ok(true)
    }

    // ------------------------------------------------------------------
    // Settings
    // ------------------------------------------------------------------

    /// Reads a user preference. Returns `None` if it was never set.
    pub fn get_setting(&self, key: &str) -> Result<Option<String>> {
        Ok(self
            .conn
            .query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| r.get(0))
            .optional()?)
    }

    /// Stores a user preference (insert or replace).
    pub fn set_setting(&mut self, key: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    // ------------------------------------------------------------------
    // Validation helpers
    // ------------------------------------------------------------------

    /// Trims a title and validates its length.
    fn clean_title(title: &str, fallback: &str) -> Result<String> {
        let t = title.trim();
        if t.chars().count() > MAX_TITLE_LEN {
            return Err(Error::InvalidInput("title too long".into()));
        }
        Ok(if t.is_empty() { fallback.to_string() } else { t.to_string() })
    }

    /// Returns `color` if valid, otherwise picks a palette colour by index.
    fn pick_color(color: Option<&str>, index: i64) -> Result<String> {
        match color {
            Some(c) if is_valid_color(c) => Ok(c.to_ascii_lowercase()),
            Some(_) => Err(Error::InvalidInput("color must be #rrggbb".into())),
            None => Ok(PALETTE[(index.unsigned_abs() as usize) % PALETTE.len()].to_string()),
        }
    }

    /// Next free position at the end of a list.
    fn next_position(&self, sql: &str, parent: Option<&str>) -> Result<i64> {
        let v: Option<i64> = match parent {
            Some(p) => self.conn.query_row(sql, [p], |r| r.get(0))?,
            None => self.conn.query_row(sql, [], |r| r.get(0))?,
        };
        Ok(v.map_or(0, |v| v + 1))
    }

    // ------------------------------------------------------------------
    // Notebooks
    // ------------------------------------------------------------------

    fn row_to_notebook(r: &Row) -> rusqlite::Result<Notebook> {
        Ok(Notebook {
            id: r.get(0)?,
            title: r.get(1)?,
            color: r.get(2)?,
            position: r.get(3)?,
            created_at: r.get(4)?,
            updated_at: r.get(5)?,
        })
    }

    /// Lists all notebooks in manual order.
    pub fn list_notebooks(&self) -> Result<Vec<Notebook>> {
        let mut st = self.conn.prepare_cached(
            "SELECT id, title, color, position, created_at, updated_at
             FROM notebooks ORDER BY position, created_at",
        )?;
        let rows = st.query_map([], Self::row_to_notebook)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Fetches a single notebook.
    pub fn get_notebook(&self, id: &str) -> Result<Notebook> {
        self.conn
            .query_row(
                "SELECT id, title, color, position, created_at, updated_at FROM notebooks WHERE id = ?1",
                [id],
                Self::row_to_notebook,
            )
            .optional()?
            .ok_or(Error::NotFound { kind: "notebook" })
    }

    /// Creates a notebook at the end of the list.
    pub fn create_notebook(&mut self, title: &str, color: Option<&str>) -> Result<Notebook> {
        let position = self.next_position("SELECT MAX(position) FROM notebooks", None)?;
        let now = now_millis();
        let nb = Notebook {
            id: new_id(),
            title: Self::clean_title(title, "Untitled Notebook")?,
            color: Self::pick_color(color, position)?,
            position,
            created_at: now,
            updated_at: now,
        };
        self.conn.execute(
            "INSERT INTO notebooks (id, title, color, position, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![nb.id, nb.title, nb.color, nb.position, nb.created_at, nb.updated_at],
        )?;
        Ok(nb)
    }

    /// Renames and/or recolours a notebook.
    pub fn update_notebook(&mut self, id: &str, title: Option<&str>, color: Option<&str>) -> Result<Notebook> {
        let mut nb = self.get_notebook(id)?;
        if let Some(t) = title {
            nb.title = Self::clean_title(t, &nb.title)?;
        }
        if let Some(c) = color {
            nb.color = Self::pick_color(Some(c), 0)?;
        }
        nb.updated_at = now_millis();
        self.conn.execute(
            "UPDATE notebooks SET title = ?2, color = ?3, updated_at = ?4 WHERE id = ?1",
            params![nb.id, nb.title, nb.color, nb.updated_at],
        )?;
        Ok(nb)
    }

    /// Deletes a notebook with all its sections and pages (cascade).
    pub fn delete_notebook(&mut self, id: &str) -> Result<()> {
        let n = self.conn.execute("DELETE FROM notebooks WHERE id = ?1", [id])?;
        if n == 0 {
            return Err(Error::NotFound { kind: "notebook" });
        }
        self.cleanup_tags()
    }

    /// Stores a new manual order. `ids` must contain notebook ids in the
    /// desired order; unknown ids are ignored.
    pub fn reorder_notebooks(&mut self, ids: &[Id]) -> Result<()> {
        self.reorder("notebooks", ids)
    }

    // ------------------------------------------------------------------
    // Sections
    // ------------------------------------------------------------------

    fn row_to_section(r: &Row) -> rusqlite::Result<Section> {
        Ok(Section {
            id: r.get(0)?,
            notebook_id: r.get(1)?,
            title: r.get(2)?,
            color: r.get(3)?,
            position: r.get(4)?,
            created_at: r.get(5)?,
            updated_at: r.get(6)?,
        })
    }

    /// Lists the sections of a notebook in manual order.
    pub fn list_sections(&self, notebook_id: &str) -> Result<Vec<Section>> {
        let mut st = self.conn.prepare_cached(
            "SELECT id, notebook_id, title, color, position, created_at, updated_at
             FROM sections WHERE notebook_id = ?1 ORDER BY position, created_at",
        )?;
        let rows = st.query_map([notebook_id], Self::row_to_section)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Fetches a single section.
    pub fn get_section(&self, id: &str) -> Result<Section> {
        self.conn
            .query_row(
                "SELECT id, notebook_id, title, color, position, created_at, updated_at
                 FROM sections WHERE id = ?1",
                [id],
                Self::row_to_section,
            )
            .optional()?
            .ok_or(Error::NotFound { kind: "section" })
    }

    /// Creates a section at the end of a notebook.
    pub fn create_section(&mut self, notebook_id: &str, title: &str, color: Option<&str>) -> Result<Section> {
        self.get_notebook(notebook_id)?; // validates existence
        let position = self.next_position(
            "SELECT MAX(position) FROM sections WHERE notebook_id = ?1",
            Some(notebook_id),
        )?;
        let now = now_millis();
        let s = Section {
            id: new_id(),
            notebook_id: notebook_id.to_string(),
            title: Self::clean_title(title, "New Section")?,
            color: Self::pick_color(color, position + 2)?,
            position,
            created_at: now,
            updated_at: now,
        };
        self.conn.execute(
            "INSERT INTO sections (id, notebook_id, title, color, position, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![s.id, s.notebook_id, s.title, s.color, s.position, s.created_at, s.updated_at],
        )?;
        Ok(s)
    }

    /// Renames and/or recolours a section.
    pub fn update_section(&mut self, id: &str, title: Option<&str>, color: Option<&str>) -> Result<Section> {
        let mut s = self.get_section(id)?;
        if let Some(t) = title {
            s.title = Self::clean_title(t, &s.title)?;
        }
        if let Some(c) = color {
            s.color = Self::pick_color(Some(c), 0)?;
        }
        s.updated_at = now_millis();
        self.conn.execute(
            "UPDATE sections SET title = ?2, color = ?3, updated_at = ?4 WHERE id = ?1",
            params![s.id, s.title, s.color, s.updated_at],
        )?;
        Ok(s)
    }

    /// Moves a section into another notebook (appended at the end).
    pub fn move_section(&mut self, id: &str, notebook_id: &str) -> Result<Section> {
        self.get_notebook(notebook_id)?;
        let position = self.next_position(
            "SELECT MAX(position) FROM sections WHERE notebook_id = ?1",
            Some(notebook_id),
        )?;
        let n = self.conn.execute(
            "UPDATE sections SET notebook_id = ?2, position = ?3, updated_at = ?4 WHERE id = ?1",
            params![id, notebook_id, position, now_millis()],
        )?;
        if n == 0 {
            return Err(Error::NotFound { kind: "section" });
        }
        self.get_section(id)
    }

    /// Deletes a section and all its pages.
    pub fn delete_section(&mut self, id: &str) -> Result<()> {
        let n = self.conn.execute("DELETE FROM sections WHERE id = ?1", [id])?;
        if n == 0 {
            return Err(Error::NotFound { kind: "section" });
        }
        self.cleanup_tags()
    }

    /// Stores a new manual order of sections.
    pub fn reorder_sections(&mut self, ids: &[Id]) -> Result<()> {
        self.reorder("sections", ids)
    }

    // ------------------------------------------------------------------
    // Pages
    // ------------------------------------------------------------------

    /// Maps a row of `SUMMARY_COLUMNS` to a [`PageSummary`].
    fn row_to_summary(r: &Row) -> rusqlite::Result<PageSummary> {
        let text: String = r.get(3)?;
        Ok(PageSummary {
            id: r.get(0)?,
            section_id: r.get(1)?,
            title: r.get(2)?,
            preview: preview(&text, PREVIEW_LEN),
            pinned: r.get(4)?,
            updated_at: r.get(5)?,
            deleted_at: r.get(6)?,
        })
    }

    /// Lists the (non deleted) pages of a section: pinned pages first, then
    /// by manual position.
    pub fn list_pages(&self, section_id: &str) -> Result<Vec<PageSummary>> {
        let mut st = self.conn.prepare_cached(
            "SELECT id, section_id, title, substr(plain_text, 1, 400), pinned, updated_at, deleted_at
             FROM pages WHERE section_id = ?1 AND deleted_at IS NULL
             ORDER BY pinned DESC, position, created_at",
        )?;
        let rows = st.query_map([section_id], Self::row_to_summary)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// The most recently edited pages across all notebooks ("All Notes").
    pub fn recent_pages(&self, limit: u32) -> Result<Vec<PageSummary>> {
        let mut st = self.conn.prepare_cached(
            "SELECT id, section_id, title, substr(plain_text, 1, 400), pinned, updated_at, deleted_at
             FROM pages WHERE deleted_at IS NULL
             ORDER BY pinned DESC, updated_at DESC LIMIT ?1",
        )?;
        let rows = st.query_map([limit], Self::row_to_summary)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Pages in "Recently Deleted", newest deletion first.
    pub fn trashed_pages(&self) -> Result<Vec<PageSummary>> {
        let mut st = self.conn.prepare_cached(
            "SELECT id, section_id, title, substr(plain_text, 1, 400), pinned, updated_at, deleted_at
             FROM pages WHERE deleted_at IS NOT NULL ORDER BY deleted_at DESC",
        )?;
        let rows = st.query_map([], Self::row_to_summary)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Pages carrying a given tag.
    pub fn pages_with_tag(&self, tag: &str) -> Result<Vec<PageSummary>> {
        let mut st = self.conn.prepare_cached(
            "SELECT p.id, p.section_id, p.title, substr(p.plain_text, 1, 400), p.pinned, p.updated_at, p.deleted_at
             FROM pages p JOIN page_tags t ON t.page_id = p.id
             WHERE t.tag = ?1 COLLATE NOCASE AND p.deleted_at IS NULL
             ORDER BY p.updated_at DESC",
        )?;
        let rows = st.query_map([tag], Self::row_to_summary)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Loads a complete page including content and tags.
    pub fn get_page(&self, id: &str) -> Result<Page> {
        let mut page = self
            .conn
            .query_row(
                "SELECT id, section_id, title, content, plain_text, pinned, position,
                        created_at, updated_at, deleted_at
                 FROM pages WHERE id = ?1",
                [id],
                |r| {
                    Ok(Page {
                        id: r.get(0)?,
                        section_id: r.get(1)?,
                        title: r.get(2)?,
                        content: r.get(3)?,
                        plain_text: r.get(4)?,
                        pinned: r.get(5)?,
                        position: r.get(6)?,
                        created_at: r.get(7)?,
                        updated_at: r.get(8)?,
                        deleted_at: r.get(9)?,
                        tags: Vec::new(),
                    })
                },
            )
            .optional()?
            .ok_or(Error::NotFound { kind: "page" })?;
        page.tags = self.page_tags(id)?;
        Ok(page)
    }

    fn page_tags(&self, page_id: &str) -> Result<Vec<String>> {
        let mut st = self
            .conn
            .prepare_cached("SELECT tag FROM page_tags WHERE page_id = ?1 ORDER BY tag COLLATE NOCASE")?;
        let rows = st.query_map([page_id], |r| r.get(0))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Creates an empty page at the end of a section.
    pub fn create_page(&mut self, section_id: &str, title: &str) -> Result<Page> {
        self.get_section(section_id)?;
        let position = self.next_position(
            "SELECT MAX(position) FROM pages WHERE section_id = ?1",
            Some(section_id),
        )?;
        let now = now_millis();
        let page = Page {
            id: new_id(),
            section_id: section_id.to_string(),
            title: Self::clean_title(title, "")?,
            content: String::new(),
            plain_text: String::new(),
            pinned: false,
            position,
            created_at: now,
            updated_at: now,
            deleted_at: None,
            tags: Vec::new(),
        };
        self.conn.execute(
            "INSERT INTO pages (id, section_id, title, content, plain_text, pinned, position, created_at, updated_at)
             VALUES (?1, ?2, ?3, '', '', 0, ?4, ?5, ?5)",
            params![page.id, page.section_id, page.title, page.position, now],
        )?;
        Ok(page)
    }

    /// Applies a partial update (autosave). HTML is sanitised here, so the
    /// database never contains unsafe markup, whatever the UI sends.
    pub fn update_page(&mut self, id: &str, update: PageUpdate) -> Result<Page> {
        let mut page = self.get_page(id)?;
        if let Some(t) = update.title {
            page.title = Self::clean_title(&t, "")?;
        }
        if let Some(c) = update.content {
            page.content = sanitize_html(&c);
            page.plain_text = html_to_text(&page.content);
        }
        if let Some(p) = update.pinned {
            page.pinned = p;
        }
        page.updated_at = now_millis();

        let tx = self.conn.transaction()?;
        tx.execute(
            "UPDATE pages SET title = ?2, content = ?3, plain_text = ?4, pinned = ?5, updated_at = ?6
             WHERE id = ?1",
            params![page.id, page.title, page.content, page.plain_text, page.pinned, page.updated_at],
        )?;
        if let Some(tags) = update.tags {
            tx.execute("DELETE FROM page_tags WHERE page_id = ?1", [id])?;
            let mut clean: Vec<String> = Vec::new();
            for t in tags {
                let t = t.trim().trim_start_matches('#').trim().to_string();
                if t.is_empty() || t.chars().count() > 64 {
                    continue;
                }
                if clean.iter().any(|c| c.eq_ignore_ascii_case(&t)) {
                    continue;
                }
                tx.execute("INSERT OR IGNORE INTO tags (name) VALUES (?1)", [&t])?;
                tx.execute("INSERT OR IGNORE INTO page_tags (page_id, tag) VALUES (?1, ?2)", params![id, t])?;
                clean.push(t);
            }
        }
        tx.commit()?;
        self.cleanup_tags()?;
        self.get_page(id)
    }

    /// Moves a page into another section (appended at the end).
    pub fn move_page(&mut self, id: &str, section_id: &str) -> Result<Page> {
        self.get_section(section_id)?;
        let position = self.next_position(
            "SELECT MAX(position) FROM pages WHERE section_id = ?1",
            Some(section_id),
        )?;
        let n = self.conn.execute(
            "UPDATE pages SET section_id = ?2, position = ?3, updated_at = ?4 WHERE id = ?1",
            params![id, section_id, position, now_millis()],
        )?;
        if n == 0 {
            return Err(Error::NotFound { kind: "page" });
        }
        self.get_page(id)
    }

    /// Creates a copy of a page in the same section.
    pub fn duplicate_page(&mut self, id: &str) -> Result<Page> {
        let src = self.get_page(id)?;
        let copy = self.create_page(&src.section_id, &format!("{} (copy)", src.title))?;
        self.update_page(
            &copy.id,
            PageUpdate { content: Some(src.content), tags: Some(src.tags), ..Default::default() },
        )
    }

    /// Moves a page to "Recently Deleted" (soft delete).
    pub fn trash_page(&mut self, id: &str) -> Result<()> {
        let n = self.conn.execute(
            "UPDATE pages SET deleted_at = ?2 WHERE id = ?1 AND deleted_at IS NULL",
            params![id, now_millis()],
        )?;
        if n == 0 {
            return Err(Error::NotFound { kind: "page" });
        }
        Ok(())
    }

    /// Restores a page from "Recently Deleted".
    pub fn restore_page(&mut self, id: &str) -> Result<()> {
        let n = self.conn.execute("UPDATE pages SET deleted_at = NULL WHERE id = ?1", [id])?;
        if n == 0 {
            return Err(Error::NotFound { kind: "page" });
        }
        Ok(())
    }

    /// Permanently deletes a page.
    pub fn delete_page(&mut self, id: &str) -> Result<()> {
        let n = self.conn.execute("DELETE FROM pages WHERE id = ?1", [id])?;
        if n == 0 {
            return Err(Error::NotFound { kind: "page" });
        }
        self.cleanup_tags()
    }

    /// Permanently deletes every page in "Recently Deleted" that is older
    /// than `older_than_days` (use `0` to empty the trash completely).
    /// Returns the number of removed pages.
    pub fn purge_trash(&mut self, older_than_days: i64) -> Result<usize> {
        let cutoff = now_millis() - older_than_days * 24 * 60 * 60 * 1000;
        let n = self
            .conn
            .execute("DELETE FROM pages WHERE deleted_at IS NOT NULL AND deleted_at <= ?1", [cutoff])?;
        self.cleanup_tags()?;
        Ok(n)
    }

    /// Stores a new manual order of pages.
    pub fn reorder_pages(&mut self, ids: &[Id]) -> Result<()> {
        self.reorder("pages", ids)
    }

    // ------------------------------------------------------------------
    // Tags
    // ------------------------------------------------------------------

    /// All tags with usage counts, alphabetically.
    pub fn list_tags(&self) -> Result<Vec<TagInfo>> {
        let mut st = self.conn.prepare_cached(
            "SELECT t.tag, COUNT(*) FROM page_tags t JOIN pages p ON p.id = t.page_id
             WHERE p.deleted_at IS NULL GROUP BY t.tag COLLATE NOCASE ORDER BY t.tag COLLATE NOCASE",
        )?;
        let rows = st.query_map([], |r| Ok(TagInfo { name: r.get(0)?, count: r.get(1)? }))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Removes tags that are no longer used by any page.
    fn cleanup_tags(&mut self) -> Result<()> {
        self.conn
            .execute("DELETE FROM tags WHERE name NOT IN (SELECT tag FROM page_tags)", [])?;
        Ok(())
    }

    // ------------------------------------------------------------------
    // Search
    // ------------------------------------------------------------------

    /// Turns free user input into a safe FTS5 query: every word becomes a
    /// quoted prefix term, so FTS5 operators typed by the user cannot cause
    /// syntax errors. All terms must match (implicit AND).
    fn fts_query(input: &str) -> Option<String> {
        let terms: Vec<String> = input
            .split_whitespace()
            .map(|w| w.replace('"', ""))
            .filter(|w| !w.is_empty())
            .map(|w| format!("\"{w}\"*"))
            .collect();
        (!terms.is_empty()).then(|| terms.join(" "))
    }

    /// Full text search across titles and bodies of all non deleted pages.
    /// Results are ranked by relevance (BM25, title weighted higher).
    pub fn search(&self, query: &str, limit: u32) -> Result<Vec<SearchHit>> {
        let Some(q) = Self::fts_query(query) else {
            return Ok(Vec::new());
        };
        let mut st = self.conn.prepare_cached(
            "SELECT p.id, p.section_id, p.title, substr(p.plain_text, 1, 400), p.pinned, p.updated_at, p.deleted_at,
                    n.title, s.title,
                    snippet(pages_fts, 1, char(2), char(3), '…', 16)
             FROM pages_fts f
             JOIN pages p ON p.rowid = f.rowid
             JOIN sections s ON s.id = p.section_id
             JOIN notebooks n ON n.id = s.notebook_id
             WHERE pages_fts MATCH ?1 AND p.deleted_at IS NULL
             ORDER BY bm25(pages_fts, 10.0, 1.0)
             LIMIT ?2",
        )?;
        let rows = st.query_map(params![q, limit], |r| {
            Ok(SearchHit {
                page: Self::row_to_summary(r)?,
                notebook_title: r.get(7)?,
                section_title: r.get(8)?,
                snippet: r.get(9)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    // ------------------------------------------------------------------
    // Ordering, export, import
    // ------------------------------------------------------------------

    /// Shared implementation of the `reorder_*` functions. `table` is one
    /// of three compile-time constants, never user input.
    fn reorder(&mut self, table: &'static str, ids: &[Id]) -> Result<()> {
        debug_assert!(matches!(table, "notebooks" | "sections" | "pages"));
        let sql = format!("UPDATE {table} SET position = ?2 WHERE id = ?1");
        let tx = self.conn.transaction()?;
        {
            let mut st = tx.prepare(&sql)?;
            for (pos, id) in ids.iter().enumerate() {
                st.execute(params![id, pos as i64])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Exports the complete database into an [`Archive`].
    pub fn export(&self) -> Result<Archive> {
        let notebooks = self.list_notebooks()?;
        let mut sections = Vec::new();
        for nb in &notebooks {
            sections.extend(self.list_sections(&nb.id)?);
        }
        let mut pages = Vec::new();
        let mut st = self.conn.prepare("SELECT id FROM pages ORDER BY section_id, position")?;
        let ids: Vec<String> = st.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
        for id in ids {
            pages.push(self.get_page(&id)?);
        }
        Ok(Archive { format_version: Archive::FORMAT_VERSION, notebooks, sections, pages })
    }

    /// Imports an [`Archive`]. Existing objects with the same id are
    /// replaced; everything else is kept. All content is sanitised again,
    /// because an archive file is untrusted input.
    pub fn import(&mut self, archive: &Archive) -> Result<()> {
        if archive.format_version > Archive::FORMAT_VERSION {
            return Err(Error::InvalidInput("archive was created by a newer version".into()));
        }
        let tx = self.conn.transaction()?;
        for nb in &archive.notebooks {
            let color = if is_valid_color(&nb.color) { nb.color.clone() } else { PALETTE[0].into() };
            tx.execute(
                "INSERT OR REPLACE INTO notebooks (id, title, color, position, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![nb.id, nb.title, color, nb.position, nb.created_at, nb.updated_at],
            )?;
        }
        for s in &archive.sections {
            let color = if is_valid_color(&s.color) { s.color.clone() } else { PALETTE[1].into() };
            tx.execute(
                "INSERT OR REPLACE INTO sections (id, notebook_id, title, color, position, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![s.id, s.notebook_id, s.title, color, s.position, s.created_at, s.updated_at],
            )?;
        }
        for p in &archive.pages {
            let content = sanitize_html(&p.content);
            let text = html_to_text(&content);
            tx.execute(
                "INSERT OR REPLACE INTO pages
                 (id, section_id, title, content, plain_text, pinned, position, created_at, updated_at, deleted_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![p.id, p.section_id, p.title, content, text, p.pinned, p.position,
                        p.created_at, p.updated_at, p.deleted_at],
            )?;
            for t in &p.tags {
                tx.execute("INSERT OR IGNORE INTO tags (name) VALUES (?1)", [t])?;
                tx.execute("INSERT OR IGNORE INTO page_tags (page_id, tag) VALUES (?1, ?2)", params![p.id, t])?;
            }
        }
        tx.commit()?;
        Ok(())
    }
}

/// Localised texts of the welcome content created on first start.
struct WelcomeTexts {
    notebook: &'static str,
    section: &'static str,
    title: &'static str,
    intro: &'static str,
    items: [&'static str; 3],
}

impl WelcomeTexts {
    /// Returns the texts for `language` (ISO 639-1), English by default.
    fn for_language(language: &str) -> Self {
        match language {
            "de" => WelcomeTexts {
                notebook: "Mein Notizbuch",
                section: "Schnelle Notizen",
                title: "Willkommen bei Notes",
                intro: "Willkommen bei <b>AUTEVICO Bureau Notes</b>.",
                items: [
                    "Notizbücher, Abschnitte und Seiten in der Seitenleiste anlegen",
                    "Text mit der Symbolleiste oder Tastenkürzeln formatieren",
                    "Wichtige Seiten anheften und alles über die Suche finden",
                ],
            },
            "fr" => WelcomeTexts {
                notebook: "Mon bloc-notes",
                section: "Notes rapides",
                title: "Bienvenue dans Notes",
                intro: "Bienvenue dans <b>AUTEVICO Bureau Notes</b>.",
                items: [
                    "Créez des blocs-notes, des sections et des pages dans la barre latérale",
                    "Mettez le texte en forme avec la barre d’outils ou les raccourcis clavier",
                    "Épinglez les pages importantes et retrouvez tout grâce à la recherche",
                ],
            },
            "nl" => WelcomeTexts {
                notebook: "Mijn notitieblok",
                section: "Snelle notities",
                title: "Welkom bij Notes",
                intro: "Welkom bij <b>AUTEVICO Bureau Notes</b>.",
                items: [
                    "Maak notitieblokken, secties en pagina’s in de zijbalk",
                    "Maak tekst op met de werkbalk of sneltoetsen",
                    "Maak belangrijke pagina’s vast en vind alles met de zoekfunctie",
                ],
            },
            "it" => WelcomeTexts {
                notebook: "Il mio blocco appunti",
                section: "Note rapide",
                title: "Benvenuto in Notes",
                intro: "Benvenuto in <b>AUTEVICO Bureau Notes</b>.",
                items: [
                    "Crea blocchi appunti, sezioni e pagine nella barra laterale",
                    "Formatta il testo con la barra degli strumenti o le scorciatoie da tastiera",
                    "Fissa le pagine importanti e trova tutto con la ricerca",
                ],
            },
            "es" => WelcomeTexts {
                notebook: "Mi bloc de notas",
                section: "Notas rápidas",
                title: "Te damos la bienvenida a Notes",
                intro: "Te damos la bienvenida a <b>AUTEVICO Bureau Notes</b>.",
                items: [
                    "Crea blocs de notas, secciones y páginas en la barra lateral",
                    "Da formato al texto con la barra de herramientas o los atajos de teclado",
                    "Fija las páginas importantes y encuéntralo todo con la búsqueda",
                ],
            },
            "pt" => WelcomeTexts {
                notebook: "O meu bloco de notas",
                section: "Notas rápidas",
                title: "Bem-vindo ao Notes",
                intro: "Bem-vindo ao <b>AUTEVICO Bureau Notes</b>.",
                items: [
                    "Crie blocos de notas, secções e páginas na barra lateral",
                    "Formate o texto com a barra de ferramentas ou os atalhos de teclado",
                    "Afixe as páginas importantes e encontre tudo com a pesquisa",
                ],
            },
            _ => WelcomeTexts {
                notebook: "My Notebook",
                section: "Quick Notes",
                title: "Welcome to Notes",
                intro: "Welcome to <b>AUTEVICO Bureau Notes</b>.",
                items: [
                    "Create notebooks, sections and pages in the sidebar",
                    "Format text with the toolbar or keyboard shortcuts",
                    "Pin important pages and find everything with search",
                ],
            },
        }
    }
}
