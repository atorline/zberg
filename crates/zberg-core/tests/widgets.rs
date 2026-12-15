#![cfg(feature = "text")]

use std::cell::Cell;
use std::rc::Rc;

use zberg_core::{
    LayoutStyle, ListWidget, Overlay, Size, TextEngine, column, compute_layout, dispatch_click,
    text,
};

fn layout(root: zberg_core::Element, w: f32, h: f32) {
    let mut engine = TextEngine::new();
    compute_layout(root, Size::new(w, h), &mut engine).unwrap();
}

#[test]
fn list_widget_windows_rows_and_selects_by_click() {
    let list = ListWidget::new(
        20.0,
        60.0,
        |value: &u32| *value as u64,
        |value, selected| {
            let label = if selected {
                format!("row {value} *")
            } else {
                format!("row {value}")
            };
            text(label)
        },
    );
    list.set_items((0..100).collect());
    assert_eq!(list.visible_range(), 0..3);

    let root = list.view();
    layout(root, 200.0, 60.0);
    let mut engine = TextEngine::new();
    compute_layout(root, Size::new(200.0, 60.0), &mut engine).unwrap();
    assert!(dispatch_click(root, 10.0, 50.0));
    assert_eq!(list.selected().get(), Some(2));
}

#[test]
fn list_scroll_to_changes_window_and_selection() {
    let list = ListWidget::new(
        20.0,
        40.0,
        |value: &u32| *value as u64,
        |value, _| text(format!("{value}")),
    );
    list.set_items((0..100).collect());
    list.scroll_to(50);
    assert_eq!(list.visible_range(), 49..51);

    let root = list.view();
    layout(root, 200.0, 40.0);
    assert!(dispatch_click(root, 10.0, 10.0));
    assert_eq!(list.selected().get(), Some(49));
}

#[test]
fn overlay_opens_in_portal_and_closes_on_click() {
    let main_clicks = Rc::new(Cell::new(0));
    let mc = main_clicks.clone();
    let dialog = Overlay::new(1);
    assert!(!dialog.is_open().get());

    dialog.open();
    let d = dialog.clone();
    let root = dialog.view(
        || {
            column()
                .style(LayoutStyle::new().size(100.0, 100.0))
                .on_click(move || mc.set(mc.get() + 1))
                .build()
        },
        |dialog| {
            let d = dialog.clone();
            column()
                .style(LayoutStyle::new().size(50.0, 50.0))
                .on_click(move || d.close())
                .build()
        },
    );
    let _ = d;
    layout(root, 200.0, 200.0);

    assert!(dispatch_click(root, 10.0, 10.0));
    assert!(!dialog.is_open().get(), "overlay handler closes");
    assert_eq!(main_clicks.get(), 0, "click did not reach main");
}

#[test]
fn overlay_escape_respects_dismissible() {
    let dialog = Overlay::new(2);
    dialog.set_dismissible(false);
    dialog.open();
    assert!(!dialog.escape());
    assert!(dialog.is_open().get());

    dialog.close();
    dialog.set_dismissible(true);
    dialog.open();
    assert!(dialog.escape());
    assert!(!dialog.is_open().get());
}
