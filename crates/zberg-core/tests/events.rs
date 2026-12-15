#![cfg(feature = "text")]

use std::cell::Cell;
use std::rc::Rc;

use zberg_core::{
    LayoutStyle, Size, TextEngine, column, compute_layout, create_scope, dispatch_click,
    dispose_scope, with_scope,
};

fn layout(root: zberg_core::Element) {
    let mut engine = TextEngine::new();
    compute_layout(root, Size::new(400.0, 400.0), &mut engine).unwrap();
}

#[test]
fn click_hits_child_and_ignores_outside() {
    let clicks = Rc::new(Cell::new(0));
    let counter = clicks.clone();
    let button = column()
        .style(LayoutStyle::new().size(100.0, 40.0))
        .on_click(move || counter.set(counter.get() + 1))
        .build();
    let root = column()
        .style(LayoutStyle::new().size(200.0, 100.0))
        .child(button)
        .build();
    layout(root);

    assert!(dispatch_click(root, 10.0, 10.0));
    assert_eq!(clicks.get(), 1);
    assert!(!dispatch_click(root, 150.0, 80.0));
    assert_eq!(clicks.get(), 1);
}

#[test]
fn nested_handlers_bubble_only_when_child_has_none() {
    let outer = Rc::new(Cell::new(0));
    let inner = Rc::new(Cell::new(0));
    let outer_c = outer.clone();
    let inner_c = inner.clone();

    let child = column()
        .style(LayoutStyle::new().size(50.0, 50.0))
        .on_click(move || inner_c.set(inner_c.get() + 1))
        .build();
    let root = column()
        .style(LayoutStyle::new().size(200.0, 200.0))
        .on_click(move || outer_c.set(outer_c.get() + 1))
        .child(child)
        .build();
    layout(root);

    assert!(dispatch_click(root, 10.0, 10.0));
    assert_eq!(
        (inner.get(), outer.get()),
        (1, 0),
        "child handles, no bubble"
    );

    assert!(dispatch_click(root, 100.0, 100.0));
    assert_eq!((inner.get(), outer.get()), (1, 1), "empty area hits outer");
}

#[test]
fn disposed_handlers_are_removed() {
    let calls = Rc::new(Cell::new(0));
    let counter = calls.clone();
    let scope = create_scope();
    let root = with_scope(scope, || {
        column()
            .style(LayoutStyle::new().size(100.0, 100.0))
            .on_click(move || counter.set(counter.get() + 1))
            .build()
    });
    layout(root);
    assert!(dispatch_click(root, 10.0, 10.0));
    dispose_scope(scope);
    assert!(!dispatch_click(root, 10.0, 10.0));
    assert_eq!(calls.get(), 1);
}
