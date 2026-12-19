// SPDX-License-Identifier: GPL-3.0-or-later

//! Application shell of AUTEVICO Bureau Notes.
//!
//! This crate is intentionally thin: it opens the database in the
//! platform specific application data directory and exposes the functions of
//! [`notes_core::Store`] as Tauri commands to the user interface. All business
//! logic lives in `notes-core`.
//!
//! Threading model: the store is kept in a `Mutex`. Commands run on Tauri's
//! async thread pool; the mutex serialises database access. SQLite operations
//! take microseconds to a few milliseconds, so contention is negligible.

#![forbid(unsafe_code)]

#[cfg(desktop)]
mod menu;
#[cfg(desktop)]
mod update;

use std::sync::Mutex;

use notes_core::{
    Archive, Error, Notebook, Page, PageSummary, PageUpdate, SearchHit, Section, Store, TagInfo,
};
use notes_core::i18n::{LANGUAGE_SETTING, SYSTEM_LANGUAGE, resolve_language, supported_language};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, Runtime, State};

/// Shared application state.
struct AppState {
    store: Mutex<Store>,
}

/// Result type of all commands; the error is serialised as a string.
type CmdResult<T> = Result<T, Error>;

/// Runs `f` with exclusive access to the store.
///
/// A poisoned mutex (a previous command panicked) is recovered: the store has
/// no in-memory invariants that could be broken, SQLite transactions protect
/// the data on disk.
fn with_store<T>(state: &State<AppState>, f: impl FnOnce(&mut Store) -> CmdResult<T>) -> CmdResult<T> {
    let mut guard = state.store.lock().unwrap_or_else(|e| e.into_inner());
    f(&mut guard)
}

// ----------------------------------------------------------------------
// Commands. Each is a one-line delegation to the core library. Argument
// names are camelCase on the JavaScript side (Tauri converts them).
// ----------------------------------------------------------------------

#[tauri::command]
fn list_notebooks(state: State<AppState>) -> CmdResult<Vec<Notebook>> {
    with_store(&state, |s| s.list_notebooks())
}

#[tauri::command]
fn create_notebook(state: State<AppState>, title: String, color: Option<String>) -> CmdResult<Notebook> {
    with_store(&state, |s| s.create_notebook(&title, color.as_deref()))
}

#[tauri::command]
fn update_notebook(state: State<AppState>, id: String, title: Option<String>, color: Option<String>) -> CmdResult<Notebook> {
    with_store(&state, |s| s.update_notebook(&id, title.as_deref(), color.as_deref()))
}

#[tauri::command]
fn delete_notebook(state: State<AppState>, id: String) -> CmdResult<()> {
    with_store(&state, |s| s.delete_notebook(&id))
}

#[tauri::command]
fn reorder_notebooks(state: State<AppState>, ids: Vec<String>) -> CmdResult<()> {
    with_store(&state, |s| s.reorder_notebooks(&ids))
}

#[tauri::command]
fn list_sections(state: State<AppState>, notebook_id: String) -> CmdResult<Vec<Section>> {
    with_store(&state, |s| s.list_sections(&notebook_id))
}

#[tauri::command]
fn create_section(state: State<AppState>, notebook_id: String, title: String, color: Option<String>) -> CmdResult<Section> {
    with_store(&state, |s| s.create_section(&notebook_id, &title, color.as_deref()))
}

#[tauri::command]
fn update_section(state: State<AppState>, id: String, title: Option<String>, color: Option<String>) -> CmdResult<Section> {
    with_store(&state, |s| s.update_section(&id, title.as_deref(), color.as_deref()))
}

#[tauri::command]
fn move_section(state: State<AppState>, id: String, notebook_id: String) -> CmdResult<Section> {
    with_store(&state, |s| s.move_section(&id, &notebook_id))
}

#[tauri::command]
fn delete_section(state: State<AppState>, id: String) -> CmdResult<()> {
    with_store(&state, |s| s.delete_section(&id))
}

#[tauri::command]
fn reorder_sections(state: State<AppState>, ids: Vec<String>) -> CmdResult<()> {
    with_store(&state, |s| s.reorder_sections(&ids))
}

#[tauri::command]
fn list_pages(state: State<AppState>, section_id: String) -> CmdResult<Vec<PageSummary>> {
    with_store(&state, |s| s.list_pages(&section_id))
}

#[tauri::command]
fn recent_pages(state: State<AppState>, limit: u32) -> CmdResult<Vec<PageSummary>> {
    with_store(&state, |s| s.recent_pages(limit.min(1000)))
}

#[tauri::command]
fn trashed_pages(state: State<AppState>) -> CmdResult<Vec<PageSummary>> {
    with_store(&state, |s| s.trashed_pages())
}

#[tauri::command]
fn pages_with_tag(state: State<AppState>, tag: String) -> CmdResult<Vec<PageSummary>> {
    with_store(&state, |s| s.pages_with_tag(&tag))
}

#[tauri::command]
fn get_page(state: State<AppState>, id: String) -> CmdResult<Page> {
    with_store(&state, |s| s.get_page(&id))
}

#[tauri::command]
fn create_page(state: State<AppState>, section_id: String, title: String) -> CmdResult<Page> {
    with_store(&state, |s| s.create_page(&section_id, &title))
}

#[tauri::command]
fn update_page(state: State<AppState>, id: String, update: PageUpdate) -> CmdResult<Page> {
    with_store(&state, |s| s.update_page(&id, update))
}

#[tauri::command]
fn move_page(state: State<AppState>, id: String, section_id: String) -> CmdResult<Page> {
    with_store(&state, |s| s.move_page(&id, &section_id))
}

#[tauri::command]
fn duplicate_page(state: State<AppState>, id: String) -> CmdResult<Page> {
    with_store(&state, |s| s.duplicate_page(&id))
}

#[tauri::command]
fn trash_page(state: State<AppState>, id: String) -> CmdResult<()> {
    with_store(&state, |s| s.trash_page(&id))
}

#[tauri::command]
fn restore_page(state: State<AppState>, id: String) -> CmdResult<()> {
    with_store(&state, |s| s.restore_page(&id))
}

#[tauri::command]
fn delete_page(state: State<AppState>, id: String) -> CmdResult<()> {
    with_store(&state, |s| s.delete_page(&id))
}

#[tauri::command]
fn empty_trash(state: State<AppState>) -> CmdResult<usize> {
    with_store(&state, |s| s.purge_trash(0))
}

#[tauri::command]
fn reorder_pages(state: State<AppState>, ids: Vec<String>) -> CmdResult<()> {
    with_store(&state, |s| s.reorder_pages(&ids))
}

#[tauri::command]
fn list_tags(state: State<AppState>) -> CmdResult<Vec<TagInfo>> {
    with_store(&state, |s| s.list_tags())
}

#[tauri::command]
fn search(state: State<AppState>, query: String) -> CmdResult<Vec<SearchHit>> {
    with_store(&state, |s| s.search(&query, 200))
}

/// Creates the localised welcome content on the very first start. Called by
/// the UI, which knows the system language on every platform.
#[tauri::command]
fn ensure_initial_content(state: State<AppState>, language: String) -> CmdResult<bool> {
    with_store(&state, |s| s.ensure_initial_content(&language))
}

/// Language information sent to the web interface.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LanguageInfo {
    /// The stored choice: `"system"` or a language code.
    preference: String,
    /// The language actually in use (always a supported code).
    language: &'static str,
    /// The language "system" resolves to, shown in the settings.
    system_language: &'static str,
}

/// Reads the stored preference (default: follow the system).
fn language_preference(store: &Store) -> String {
    store
        .get_setting(LANGUAGE_SETTING)
        .ok()
        .flatten()
        .unwrap_or_else(|| SYSTEM_LANGUAGE.to_string())
}

/// Resolves a preference against the locales of the operating system.
/// `sys_locale` works on all five platforms (Windows, macOS, Linux, Android,
/// iOS); English is used when no system language is translated.
fn effective_language(preference: &str) -> &'static str {
    let locales: Vec<String> = sys_locale::get_locales().collect();
    resolve_language(Some(preference), locales.iter().map(String::as_str))
}

/// (Re-)builds the native menu in the given language (desktop only).
#[cfg(desktop)]
fn install_menu<R: Runtime>(app: &AppHandle<R>, language: &str, preference: &str) -> tauri::Result<()> {
    app.set_menu(menu::build(app, language, preference)?)?;
    Ok(())
}
#[cfg(mobile)]
fn install_menu<R: Runtime>(_app: &AppHandle<R>, _language: &str, _preference: &str) -> tauri::Result<()> {
    Ok(())
}

/// Returns the language preference and the language in use.
#[tauri::command]
fn get_language(state: State<AppState>) -> CmdResult<LanguageInfo> {
    let preference = with_store(&state, |s| Ok(language_preference(s)))?;
    let language = effective_language(&preference);
    Ok(LanguageInfo { preference, language, system_language: effective_language(SYSTEM_LANGUAGE) })
}

/// Stores a new language preference (`"system"` or a supported code),
/// rebuilds the native menu and tells the web interface to reload its texts.
#[tauri::command]
fn set_language<R: Runtime>(app: AppHandle<R>, state: State<AppState>, preference: String) -> CmdResult<LanguageInfo> {
    apply_language(&app, &state, &preference)
}

fn apply_language<R: Runtime>(app: &AppHandle<R>, state: &State<AppState>, preference: &str) -> CmdResult<LanguageInfo> {
    let preference = if preference == SYSTEM_LANGUAGE {
        SYSTEM_LANGUAGE
    } else {
        supported_language(preference).ok_or_else(|| Error::InvalidInput("unsupported language".into()))?
    };
    with_store(state, |s| s.set_setting(LANGUAGE_SETTING, preference))?;
    let language = effective_language(preference);
    // A failing menu rebuild must not lose the stored choice; report it only.
    if let Err(e) = install_menu(app, language, preference) {
        eprintln!("menu rebuild failed: {e}");
    }
    let info = LanguageInfo {
        preference: preference.to_string(),
        language,
        system_language: effective_language(SYSTEM_LANGUAGE),
    };
    let _ = app.emit("language-changed", &info);
    Ok(info)
}

/// Handles clicks in the native menu. Language and window items are handled
/// here; every other id is forwarded to the web interface.
#[cfg(desktop)]
fn handle_menu_event<R: Runtime>(app: &AppHandle<R>, id: &str) {
    if let Some(pref) = id.strip_prefix("lang:") {
        let state = app.state::<AppState>();
        if let Err(e) = apply_language(app, &state, pref) {
            eprintln!("language change failed: {e}");
        }
        return;
    }
    match id {
        "quit" => app.exit(0),
        "close-window" => {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.close();
            }
        }
        other => {
            let _ = app.emit("menu-action", other);
        }
    }
}

/// Settings key: check for updates automatically at start-up ("true"/"false").
const AUTO_UPDATE_SETTING: &str = "auto_update";

/// Whether updates are checked automatically (default: yes).
#[tauri::command]
fn get_auto_update(state: State<AppState>) -> CmdResult<bool> {
    with_store(&state, |s| Ok(s.get_setting(AUTO_UPDATE_SETTING)?.as_deref() != Some("false")))
}

/// Turns the automatic update check on or off.
#[tauri::command]
fn set_auto_update(state: State<AppState>, enabled: bool) -> CmdResult<()> {
    with_store(&state, |s| s.set_setting(AUTO_UPDATE_SETTING, if enabled { "true" } else { "false" }))
}

/// Mobile builds: updates come from the app stores.
#[cfg(mobile)]
#[tauri::command]
async fn check_update() -> Result<Option<()>, String> {
    Err("unsupported".into())
}
#[cfg(mobile)]
#[tauri::command]
async fn install_update() -> Result<(), String> {
    Err("unsupported".into())
}
#[cfg(desktop)]
use update::{check_update, install_update};

/// Writes a JSON backup to `path`. The path comes from the native "save"
/// dialog, i.e. it was chosen by the user.
#[tauri::command]
fn export_to_file(state: State<AppState>, path: String) -> CmdResult<()> {
    let archive = with_store(&state, |s| s.export())?;
    std::fs::write(path, serde_json::to_vec_pretty(&archive)?)?;
    Ok(())
}

/// Imports a JSON backup chosen with the native "open" dialog.
#[tauri::command]
fn import_from_file(state: State<AppState>, path: String) -> CmdResult<()> {
    // Refuse absurdly large files to avoid exhausting memory.
    const MAX: u64 = 512 * 1024 * 1024;
    if std::fs::metadata(&path)?.len() > MAX {
        return Err(Error::InvalidInput("file too large".into()));
    }
    let archive: Archive = serde_json::from_slice(&std::fs::read(path)?)?;
    with_store(&state, |s| s.import(&archive))
}

/// Builds and runs the application. Shared by desktop and mobile entries.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(desktop)]
    let builder = builder.on_menu_event(|app, event| handle_menu_event(app, event.id().as_ref()));
    #[cfg(desktop)]
    let builder = builder
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init());
    builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            // Platform specific, per-user data directory, e.g.
            //   Linux:   ~/.local/share/org.autevico.bureau.notes
            //   macOS:   ~/Library/Application Support/org.autevico.bureau.notes
            //   Windows: %APPDATA%\org.autevico.bureau.notes
            //   Android/iOS: the private app sandbox.
            let dir = app.path().app_data_dir()?;
            let mut store = Store::open(dir.join("notes.sqlite3"))?;
            // Housekeeping: remove pages that stayed in the trash too long.
            store.purge_trash(notes_core::store::TRASH_RETENTION_DAYS)?;
            let preference = language_preference(&store);
            app.manage(AppState { store: Mutex::new(store) });
            install_menu(app.handle(), effective_language(&preference), &preference)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_notebooks, create_notebook, update_notebook, delete_notebook, reorder_notebooks,
            list_sections, create_section, update_section, move_section, delete_section, reorder_sections,
            list_pages, recent_pages, trashed_pages, pages_with_tag, get_page, create_page, update_page,
            move_page, duplicate_page, trash_page, restore_page, delete_page, empty_trash, reorder_pages,
            list_tags, search, ensure_initial_content, get_language, set_language,
            get_auto_update, set_auto_update, check_update, install_update, export_to_file, import_from_file,
        ])
        .run(tauri::generate_context!())
        .expect("error while running AUTEVICO Bureau Notes");
}
