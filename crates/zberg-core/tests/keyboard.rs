#![cfg(feature = "text")]

use std::cell::Cell;
use std::rc::Rc;

use zberg_core::{
    Key, LayoutStyle, Size, TextEngine, TextInput, column, compute_layout, dispatch_click,
    dispatch_key, focusables, text,
};

fn layout(root: zberg_core::Element) {
    let mut engine = TextEngine::new();
    compute_layout(root, Size::new(300.0, 100.0), &mut engine).unwrap();
}

#[test]
fn text_input_edits_through_key_dispatch() {
    let input = TextInput::new("");
    let root = column()
        .style(LayoutStyle::new().size(300.0, 100.0))
        .child(input.view())
        .build();
    layout(root);
    let focusable = focusables(root)[0];

    assert!(dispatch_key(focusable, Key::Char('h')));
    assert!(dispatch_key(focusable, Key::Char('i')));
    assert_eq!(input.text(), "hi");
    assert!(dispatch_key(focusable, Key::Left));
    assert!(dispatch_key(focusable, Key::Char('X')));
    assert_eq!(input.text(), "hXi");
    assert!(dispatch_key(focusable, Key::Backspace));
    assert_eq!(input.text(), "hi");
}

#[test]
fn key_bubbles_when_child_returns_false() {
    let hits = Rc::new(Cell::new(0));
    let counter = hits.clone();
    let child = column()
        .style(LayoutStyle::new().size(50.0, 20.0))
        .on_key(|_| false)
        .child(text("child"))
        .build();
    let root = column()
        .style(LayoutStyle::new().size(100.0, 100.0))
        .on_key(move |key| {
            if key == Key::Enter {
                counter.set(counter.get() + 1);
                true
            } else {
                false
            }
        })
        .child(child)
        .build();
    layout(root);

    let nodes = focusables(root);
    assert_eq!(nodes.len(), 2);
    assert!(dispatch_key(nodes[0], Key::Enter));
    assert_eq!(hits.get(), 1);
    assert!(!dispatch_key(nodes[0], Key::Escape));
}

#[test]
fn menu_widget_navigates_and_selects_with_keys() {
    use std::cell::RefCell;
    use zberg_core::MenuWidget;

    let menu = MenuWidget::new(vec!["One".into(), "Two".into(), "Three".into()]);
    menu.open();
    let picked: Rc<RefCell<Option<usize>>> = Rc::new(RefCell::new(None));
    let slot = picked.clone();
    let root = menu.view(move |index| *slot.borrow_mut() = Some(index));
    let target = focusables(root)[0];

    assert!(dispatch_key(target, Key::Down));
    assert_eq!(menu.active(), Some(1));
    assert!(dispatch_key(target, Key::Enter));
    assert_eq!(*picked.borrow(), Some(1));
    assert!(!menu.is_open());

    menu.open();
    assert!(dispatch_key(target, Key::Escape));
    assert!(!menu.is_open());
}

#[test]
fn overlay_escape_closes_through_view_key_handler() {
    use zberg_core::Overlay;

    let dialog = Overlay::new(7);
    dialog.open();
    let root = dialog.view(
        || {
            column()
                .style(LayoutStyle::new().size(100.0, 100.0))
                .build()
        },
        |_| {
            column()
                .style(LayoutStyle::new().size(50.0, 50.0))
                .child(text("dialog"))
                .build()
        },
    );
    let target = focusables(root)[0];
    assert!(dispatch_key(target, Key::Escape));
    assert!(!dialog.is_open().get());
}

#[test]
fn shift_selection_then_type_replaces() {
    let input = TextInput::new("hello");
    let root = column()
        .style(LayoutStyle::new().size(300.0, 100.0))
        .child(input.view())
        .build();
    layout(root);
    let target = focusables(root)[0];
    assert!(dispatch_key(target, Key::SelectLeft));
    assert!(dispatch_key(target, Key::SelectLeft));
    assert!(dispatch_key(target, Key::SelectLeft));
    assert!(dispatch_key(target, Key::Char('Z')));
    assert_eq!(input.text(), "heZ");
}

#[test]
fn inert_subtree_blocks_clicks_focus_and_keys() {
    use std::cell::Cell;
    use std::rc::Rc;

    let clicks = Rc::new(Cell::new(0));
    let c1 = clicks.clone();
    let c2 = clicks.clone();
    let keys = Rc::new(Cell::new(0));
    let k = keys.clone();
    let behind = column()
        .style(LayoutStyle::new().size(100.0, 100.0))
        .on_click(move || c1.set(c1.get() + 1))
        .on_key(move |_| {
            k.set(k.get() + 1);
            true
        })
        .build();
    let enabled = column()
        .style(LayoutStyle::new().size(100.0, 100.0))
        .on_click(move || c2.set(c2.get() + 1))
        .build();
    let root = zberg_core::row()
        .style(LayoutStyle::new().size(200.0, 100.0))
        .child(column().inert(true).child(behind).build())
        .child(enabled)
        .build();
    layout(root);
    assert!(!dispatch_click(root, 10.0, 10.0));
    assert_eq!(clicks.get(), 0);
    assert!(dispatch_click(root, 150.0, 10.0));
    assert_eq!(clicks.get(), 1);
    assert!(focusables(root).is_empty(), "inert keys are not focusable");
}
