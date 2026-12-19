// SPDX-License-Identifier: GPL-3.0-or-later

//! Integration tests for the persistence layer.

use notes_core::{PageUpdate, Store};

/// Helper: store with one notebook and one section.
fn setup() -> (Store, String) {
    let mut s = Store::open_in_memory().unwrap();
    let nb = s.create_notebook("Work", None).unwrap();
    let sec = s.create_section(&nb.id, "Meetings", None).unwrap();
    (s, sec.id)
}

#[test]
fn initial_content_is_created_once() {
    let mut s = Store::open_in_memory().unwrap();
    assert!(s.ensure_initial_content("en").unwrap());
    assert!(!s.ensure_initial_content("en").unwrap());
    assert_eq!(s.list_notebooks().unwrap().len(), 1);
}

#[test]
fn initial_content_is_localised() {
    for (lang, notebook) in [("de", "Mein Notizbuch"), ("fr", "Mon bloc-notes"), ("nl", "Mijn notitieblok"), ("it", "Il mio blocco appunti"), ("es", "Mi bloc de notas"), ("pt", "O meu bloco de notas"), ("xx", "My Notebook")] {
        let mut s = Store::open_in_memory().unwrap();
        s.ensure_initial_content(lang).unwrap();
        assert_eq!(s.list_notebooks().unwrap()[0].title, notebook);
        assert_eq!(s.search("AUTEVICO", 10).unwrap().len(), 1);
    }
}

#[test]
fn page_crud_and_sanitising() {
    let (mut s, sec) = setup();
    let p = s.create_page(&sec, "Kickoff").unwrap();
    let p = s
        .update_page(
            &p.id,
            PageUpdate {
                content: Some("<p>Agenda<script>x()</script></p>".into()),
                tags: Some(vec!["#project".into(), "Project".into(), " urgent ".into()]),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(p.content, "<p>Agenda</p>");
    assert_eq!(p.plain_text, "Agenda");
    assert_eq!(p.tags, vec!["project", "urgent"]);
    assert_eq!(s.list_tags().unwrap().len(), 2);
}

#[test]
fn pinned_pages_come_first() {
    let (mut s, sec) = setup();
    let _a = s.create_page(&sec, "A").unwrap();
    let b = s.create_page(&sec, "B").unwrap();
    s.update_page(&b.id, PageUpdate { pinned: Some(true), ..Default::default() }).unwrap();
    let list = s.list_pages(&sec).unwrap();
    assert_eq!(list[0].title, "B");
}

#[test]
fn trash_restore_and_purge() {
    let (mut s, sec) = setup();
    let p = s.create_page(&sec, "Old").unwrap();
    s.trash_page(&p.id).unwrap();
    assert!(s.list_pages(&sec).unwrap().is_empty());
    assert_eq!(s.trashed_pages().unwrap().len(), 1);
    s.restore_page(&p.id).unwrap();
    assert_eq!(s.list_pages(&sec).unwrap().len(), 1);
    s.trash_page(&p.id).unwrap();
    assert_eq!(s.purge_trash(0).unwrap(), 1);
    assert!(s.get_page(&p.id).is_err());
}

#[test]
fn full_text_search_with_prefix_and_umlauts() {
    let (mut s, sec) = setup();
    let p = s.create_page(&sec, "Einkaufsliste").unwrap();
    s.update_page(&p.id, PageUpdate { content: Some("<p>Äpfel und Brötchen</p>".into()), ..Default::default() })
        .unwrap();
    let other = s.create_page(&sec, "Other").unwrap();
    s.update_page(&other.id, PageUpdate { content: Some("<p>nothing</p>".into()), ..Default::default() })
        .unwrap();

    // Prefix + diacritics insensitive.
    let hits = s.search("brot", 10).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].page.id, p.id);
    assert_eq!(hits[0].notebook_title, "Work");
    // FTS operators typed by a user must not break the query.
    assert!(s.search("\"AND OR NEAR(", 10).is_ok());
    // Deleted pages are not found.
    s.trash_page(&p.id).unwrap();
    assert!(s.search("apfel", 10).unwrap().is_empty());
}

#[test]
fn delete_notebook_cascades() {
    let mut s = Store::open_in_memory().unwrap();
    let nb = s.create_notebook("X", None).unwrap();
    let sec = s.create_section(&nb.id, "Y", None).unwrap();
    let p = s.create_page(&sec.id, "Z").unwrap();
    s.delete_notebook(&nb.id).unwrap();
    assert!(s.get_page(&p.id).is_err());
    assert!(s.get_section(&sec.id).is_err());
}

#[test]
fn invalid_color_is_rejected() {
    let mut s = Store::open_in_memory().unwrap();
    assert!(s.create_notebook("X", Some("red; background:url(x)")).is_err());
    assert!(s.create_notebook("X", Some("#A0B1C2")).is_ok());
}

#[test]
fn move_duplicate_reorder() {
    let (mut s, sec) = setup();
    let nb = s.list_notebooks().unwrap()[0].id.clone();
    let sec2 = s.create_section(&nb, "Other", None).unwrap();
    let a = s.create_page(&sec, "A").unwrap();
    let b = s.create_page(&sec, "B").unwrap();
    s.reorder_pages(&[b.id.clone(), a.id.clone()]).unwrap();
    assert_eq!(s.list_pages(&sec).unwrap()[0].id, b.id);
    let d = s.duplicate_page(&a.id).unwrap();
    assert_eq!(d.title, "A (copy)");
    s.move_page(&a.id, &sec2.id).unwrap();
    assert_eq!(s.list_pages(&sec2.id).unwrap().len(), 1);
}

#[test]
fn export_import_roundtrip() {
    let (mut s, sec) = setup();
    let p = s.create_page(&sec, "Keep").unwrap();
    s.update_page(&p.id, PageUpdate { tags: Some(vec!["t".into()]), ..Default::default() }).unwrap();
    let archive = s.export().unwrap();
    let json = serde_json::to_string(&archive).unwrap();

    let mut other = Store::open_in_memory().unwrap();
    other.import(&serde_json::from_str(&json).unwrap()).unwrap();
    assert_eq!(other.export().unwrap(), archive);
}

#[test]
fn file_database_persists() {
    let dir = std::env::temp_dir().join(format!("notes-test-{}", notes_core::new_id()));
    let path = dir.join("notes.db");
    {
        let mut s = Store::open(&path).unwrap();
        s.create_notebook("Persist", None).unwrap();
    }
    let s = Store::open(&path).unwrap();
    assert_eq!(s.list_notebooks().unwrap()[0].title, "Persist");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn settings_roundtrip() {
    let mut s = Store::open_in_memory().unwrap();
    assert_eq!(s.get_setting("language").unwrap(), None);
    s.set_setting("language", "de").unwrap();
    s.set_setting("language", "nl").unwrap();
    assert_eq!(s.get_setting("language").unwrap().as_deref(), Some("nl"));
}
