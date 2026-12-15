use zberg_core::{ListStore, ScrollState, VirtualList, memo};

#[derive(Clone, Debug, PartialEq)]
struct Row {
    id: u64,
    label: &'static str,
}

#[test]
fn replace_diffs_by_key_and_reuses_signals() {
    let store = ListStore::new(|row: &Row| row.id);
    store.replace(vec![Row { id: 1, label: "a" }, Row { id: 2, label: "b" }]);
    let len = store.len();
    let doubled = memo(move || len.get() * 2);
    assert_eq!(doubled.get(), 4);

    let second = store.item(1).unwrap();
    store.replace(vec![Row { id: 2, label: "bb" }, Row { id: 3, label: "c" }]);

    assert_eq!(store.len().get(), 2);
    assert_eq!(doubled.get(), 4);
    assert_eq!(second.get().label, "bb", "signal for key 2 is reused");
    assert_eq!(store.key_index(1), None);
    assert_eq!(store.key_index(3), Some(1));
    assert_eq!(store.get(0).unwrap().label, "bb");
}

#[test]
fn push_remove_and_set_keep_index_consistent() {
    let store = ListStore::new(|row: &Row| row.id);
    store.push(Row { id: 1, label: "a" });
    store.push(Row { id: 2, label: "b" });
    store.push(Row { id: 3, label: "c" });

    store.set(1, Row { id: 2, label: "B" });
    assert_eq!(store.get(1).unwrap().label, "B");

    let removed = store.remove(0).unwrap();
    assert_eq!(removed.id, 1);
    assert_eq!(store.key_index(2), Some(0));
    assert_eq!(store.key_index(3), Some(1));
    assert_eq!(store.get(0).unwrap().id, 2);
    assert_eq!(store.len().get(), 2);
}

#[test]
fn version_changes_on_structural_edits() {
    let store: ListStore<Row> = ListStore::new(|row: &Row| row.id);
    let version = store.version();
    let start = version.get();
    store.push(Row { id: 1, label: "a" });
    assert!(version.get() > start);
    store.set(0, Row { id: 1, label: "b" });
    let after_set = version.get();
    store.set(0, Row { id: 1, label: "c" });
    assert_eq!(version.get(), after_set, "set is not structural");
}

#[test]
fn visible_range_applies_overscan_and_clamps() {
    let list = VirtualList::new(44.0, 2);
    assert_eq!(list.visible_range(100.0, 220.0, 1000), 0..9);
    assert_eq!(list.visible_range(0.0, 220.0, 3), 0..3);
    assert_eq!(list.visible_range(0.0, 0.0, 100), 0..0);
    assert_eq!(list.total_height(10), 440.0);
}

#[test]
fn ensure_visible_scrolls_minimally() {
    let list = VirtualList::new(44.0, 0);
    assert_eq!(list.ensure_visible(10, 0.0, 220.0, 100), 264.0);
    assert_eq!(list.ensure_visible(0, 264.0, 220.0, 100), 0.0);
    assert_eq!(list.ensure_visible(2, 0.0, 220.0, 100), 0.0);
}

#[test]
fn scroll_state_clamps_to_content() {
    let scroll = ScrollState::new(0.0);
    scroll.scroll_to(400.0, 200.0, 500.0);
    assert_eq!(scroll.offset().get(), 300.0);
    scroll.scroll_by(-50.0, 200.0, 500.0);
    assert_eq!(scroll.offset().get(), 250.0);
    scroll.scroll_by(-1000.0, 200.0, 500.0);
    assert_eq!(scroll.offset().get(), 0.0);
}
