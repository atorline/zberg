#![cfg(feature = "text")]

use std::cell::Cell;
use std::rc::Rc;

use zberg_core::{
    Key, LayoutStyle, Size, TextEngine, TextInput, column, compute_layout, dispatch_key,
    focusables, text,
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
