use zberg_core::{FocusKey, FocusManager, TextEdit};

#[test]
fn typing_moves_cursor() {
    let mut edit = TextEdit::new();
    edit.insert("hello");
    assert_eq!(edit.text(), "hello");
    assert_eq!(edit.cursor(), 5);
    edit.insert(" world");
    assert_eq!(edit.text(), "hello world");
}

#[test]
fn selection_is_replaced() {
    let mut edit = TextEdit::with_text("hello");
    edit.select(1, 4);
    assert_eq!(edit.selected_text(), Some("ell"));
    edit.insert("i");
    assert_eq!(edit.text(), "hio");
    assert_eq!(edit.cursor(), 2);
}

#[test]
fn reverse_selection_is_normalized() {
    let mut edit = TextEdit::with_text("abcdef");
    edit.select(5, 2);
    assert_eq!(edit.selection(), Some((2, 5)));
    assert_eq!(edit.selected_text(), Some("cde"));
}

#[test]
fn deleting_a_grapheme_cluster_is_atomic() {
    let mut edit = TextEdit::with_text("a👩‍👩‍👧‍👦b");
    edit.set_cursor(edit.text().len() - 1);
    assert!(edit.delete_backward());
    assert_eq!(edit.text(), "ab");
}

#[test]
fn cursor_moves_by_grapheme() {
    let mut edit = TextEdit::with_text("a👩‍👩‍👧‍👦b");
    edit.set_cursor(0);
    edit.move_right(false);
    assert_eq!(edit.cursor(), 1);
    edit.move_right(false);
    assert_eq!(edit.cursor(), 1 + "👩‍👩‍👧‍👦".len());
    edit.move_left(false);
    assert_eq!(edit.cursor(), 1);
}

#[test]
fn home_and_end_are_line_relative() {
    let mut edit = TextEdit::with_text("abc\ndefg");
    edit.set_cursor(6); // inside "defg"
    edit.move_home(false);
    assert_eq!(edit.cursor(), 4);
    edit.move_end(false);
    assert_eq!(edit.cursor(), 8);
}

#[test]
fn undo_and_redo_restore_text_and_selection() {
    let mut edit = TextEdit::new();
    edit.insert("abc");
    edit.select(1, 3);
    edit.insert("Z");
    assert_eq!(edit.text(), "aZ");

    assert!(edit.undo());
    assert_eq!(edit.text(), "abc");
    assert_eq!(edit.selection(), Some((1, 3)));

    assert!(edit.redo());
    assert_eq!(edit.text(), "aZ");
}

#[test]
fn undo_history_clears_redo_on_new_edit() {
    let mut edit = TextEdit::new();
    edit.insert("a");
    edit.undo();
    assert!(edit.can_redo());
    edit.insert("b");
    assert!(!edit.can_redo());
    assert_eq!(edit.text(), "b");
}

#[test]
fn cut_removes_and_returns_selection() {
    let mut edit = TextEdit::with_text("hello");
    edit.select(1, 3);
    assert_eq!(edit.cut().as_deref(), Some("el"));
    assert_eq!(edit.text(), "hlo");
    assert_eq!(edit.cursor(), 1);
}

#[test]
fn forward_delete_removes_next_grapheme() {
    let mut edit = TextEdit::with_text("a👍🏽b");
    edit.set_cursor(1);
    assert!(edit.delete_forward());
    assert_eq!(edit.text(), "ab");
}

#[test]
fn focus_order_cycles_and_rejects_unknown() {
    let mut focus = FocusManager::new();
    let a = FocusKey::new(1);
    let b = FocusKey::new(2);
    focus.add(a);
    focus.add(b);

    assert_eq!(focus.focus_next(), Some(a));
    assert_eq!(focus.focus_next(), Some(b));
    assert_eq!(focus.focus_next(), Some(a));
    assert_eq!(focus.focus_prev(), Some(b));
    assert!(!focus.focus(FocusKey::new(9)));
    focus.remove(b);
    assert_eq!(focus.focused(), Some(a));
}

#[test]
fn delete_at_boundaries_is_noop() {
    let mut edit = TextEdit::new();
    assert!(!edit.delete_backward());
    assert!(!edit.delete_forward());
    assert!(!edit.undo());
    assert!(!edit.redo());
}
