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
