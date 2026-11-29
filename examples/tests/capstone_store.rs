//! Integration test for the capstone core library — exercises the public
//! `Store` API from outside, like the capstone's Tauri app would.

use course_examples::capstone::{ClipError, Note, Store};
use tempfile::tempdir;

#[test]
fn store_roundtrip_from_outside() {
    let dir = tempdir().unwrap();
    let mut store = Store::new(dir.path().to_path_buf()).unwrap();

    let id = store
        .save(&Note::new("integration", "test").unwrap())
        .unwrap();
    let note = store.get(id).unwrap().unwrap();
    assert_eq!(note.title, "integration");
    assert_eq!(note.body, "test");

    store.delete(id).unwrap();
    assert_eq!(store.get(id).unwrap(), None);
}

#[test]
fn missing_note_is_a_typed_error() {
    let dir = tempdir().unwrap();
    let store = Store::new(dir.path().to_path_buf()).unwrap();
    assert!(matches!(store.delete(42), Err(ClipError::NotFound(42))));
}

#[test]
fn reopening_store_preserves_existing_notes_and_advances_ids() {
    let dir = tempdir().unwrap();
    let first_id = {
        let mut store = Store::new(dir.path().to_path_buf()).unwrap();
        store.save(&Note::new("first", "body").unwrap()).unwrap()
    };

    let mut reopened = Store::new(dir.path().to_path_buf()).unwrap();
    let second_id = reopened
        .save(&Note::new("second", "body").unwrap())
        .unwrap();

    assert_eq!(second_id, first_id + 1);
    assert_eq!(reopened.load_all().unwrap().len(), 2);
}
