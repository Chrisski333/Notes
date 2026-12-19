// SPDX-License-Identifier: GPL-3.0-or-later

//! Plain data types of the application.
//!
//! The hierarchy follows Microsoft OneNote:
//!
//! ```text
//! Notebook ──< Section ──< Page
//!                          Page >──< Tag
//! ```
//!
//! All identifiers are random UUIDs (v4) encoded as strings. Random IDs make
//! it possible to later synchronise or merge databases from several devices
//! without conflicts. Timestamps are stored as Unix milliseconds (UTC).
//!
//! The structs derive `Serialize`/`Deserialize` so they can be transferred to
//! the user interface (JSON over Tauri IPC) and written to export files.
//! Field names are converted to `camelCase`, the convention of TypeScript.

use serde::{Deserialize, Serialize};

/// Identifier type used for every entity.
pub type Id = String;

/// Creates a fresh random identifier.
pub fn new_id() -> Id {
    uuid::Uuid::new_v4().to_string()
}

/// Returns the current time as Unix milliseconds.
pub fn now_millis() -> i64 {
    // `unix_timestamp_nanos` cannot fail; dividing yields milliseconds.
    (time::OffsetDateTime::now_utc().unix_timestamp_nanos() / 1_000_000) as i64
}

/// A notebook is the top level container (like a binder in OneNote).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Notebook {
    /// Unique identifier.
    pub id: Id,
    /// Display name.
    pub title: String,
    /// Accent colour as `#rrggbb`, shown next to the name.
    pub color: String,
    /// Manual sort position (ascending).
    pub position: i64,
    /// Creation time (Unix ms).
    pub created_at: i64,
    /// Time of the last modification (Unix ms).
    pub updated_at: i64,
}

/// A section groups pages inside a notebook (the "tabs" of OneNote).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Section {
    /// Unique identifier.
    pub id: Id,
    /// Owning notebook.
    pub notebook_id: Id,
    /// Display name.
    pub title: String,
    /// Accent colour as `#rrggbb`.
    pub color: String,
    /// Manual sort position (ascending).
    pub position: i64,
    /// Creation time (Unix ms).
    pub created_at: i64,
    /// Time of the last modification (Unix ms).
    pub updated_at: i64,
}

/// A page is a single note with rich text content.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Page {
    /// Unique identifier.
    pub id: Id,
    /// Owning section.
    pub section_id: Id,
    /// Title of the page (first line in Apple Notes terms).
    pub title: String,
    /// Sanitised HTML body (see [`crate::sanitize`]).
    pub content: String,
    /// Plain text version of the body, used for previews and search.
    pub plain_text: String,
    /// Pinned pages are listed first (Apple Notes behaviour).
    pub pinned: bool,
    /// Manual sort position (ascending).
    pub position: i64,
    /// Creation time (Unix ms).
    pub created_at: i64,
    /// Time of the last modification (Unix ms).
    pub updated_at: i64,
    /// Set when the page was moved to "Recently Deleted" (Unix ms).
    pub deleted_at: Option<i64>,
    /// Names of the tags attached to the page.
    pub tags: Vec<String>,
}

/// Lightweight page representation for lists (no full body).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageSummary {
    /// Unique identifier.
    pub id: Id,
    /// Owning section.
    pub section_id: Id,
    /// Page title.
    pub title: String,
    /// The first characters of the body.
    pub preview: String,
    /// Whether the page is pinned.
    pub pinned: bool,
    /// Time of the last modification (Unix ms).
    pub updated_at: i64,
    /// Set for pages in "Recently Deleted".
    pub deleted_at: Option<i64>,
}

/// A search hit including a highlighted snippet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchHit {
    /// The matching page.
    pub page: PageSummary,
    /// Title of the notebook the page belongs to.
    pub notebook_title: String,
    /// Title of the section the page belongs to.
    pub section_title: String,
    /// Text snippet; matches are wrapped in `\u{2}` / `\u{3}` control
    /// characters. The UI turns them into highlight elements, which avoids
    /// ever injecting HTML produced from user data.
    pub snippet: String,
}

/// Tag with the number of (non deleted) pages using it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TagInfo {
    /// Tag name (unique, case-insensitive).
    pub name: String,
    /// Number of pages carrying the tag.
    pub count: i64,
}

/// Fields of a page that can be changed by the editor.
///
/// Every field is optional: only the provided fields are updated. This keeps
/// autosave requests small (e.g. only `content` while typing).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageUpdate {
    /// New title.
    pub title: Option<String>,
    /// New (unsanitised) HTML body. It is sanitised by the store.
    pub content: Option<String>,
    /// New pinned state.
    pub pinned: Option<bool>,
    /// Complete new list of tags.
    pub tags: Option<Vec<String>>,
}

/// Complete dump of the database used for export, import and backups.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Archive {
    /// Format version of the archive, see [`Archive::FORMAT_VERSION`].
    pub format_version: u32,
    /// All notebooks.
    pub notebooks: Vec<Notebook>,
    /// All sections.
    pub sections: Vec<Section>,
    /// All pages, including those in "Recently Deleted".
    pub pages: Vec<Page>,
}

impl Archive {
    /// Current version of the archive format.
    pub const FORMAT_VERSION: u32 = 1;
}

/// Checks that a colour is a CSS hex colour of the form `#rrggbb`.
///
/// Colours are inserted into style attributes by the UI, therefore only this
/// strict format is accepted (no CSS injection possible).
pub fn is_valid_color(color: &str) -> bool {
    color.len() == 7
        && color.starts_with('#')
        && color[1..].chars().all(|c| c.is_ascii_hexdigit())
}

/// Default accent colours derived from the application icon. New notebooks and
/// sections cycle through this list.
pub const PALETTE: &[&str] = &[
    "#003366", // dark navy  (icon gradient start)
    "#006699", // petrol blue (icon gradient end)
    "#6699ff", // baby blue
    "#ff6600", // orange
    "#9900cc", // purple
    "#ff00ff", // magenta
    "#0000ff", // blue
    "#000066", // midnight
];
