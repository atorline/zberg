#![cfg(feature = "text")]

use zberg_core::{
    EdgeInsets, LayoutStyle, Size, TextEngine, TextStyle, column, compute_layout, node_layout, row,
    text, text_with_style,
};

#[test]
fn fixed_boxes_respect_padding_and_gap() {
    let mut engine = TextEngine::new();
    let a = column().style(LayoutStyle::new().size(100.0, 20.0)).build();
    let b = column().style(LayoutStyle::new().size(100.0, 20.0)).build();
    let root = row()
        .style(
            LayoutStyle::new()
                .size(300.0, 50.0)
                .padding(EdgeInsets::all(10.0))
                .gap(5.0),
        )
        .child(a)
        .child(b)
        .build();

    compute_layout(root, Size::new(300.0, 50.0), &mut engine).unwrap();

    let ra = node_layout(a).unwrap();
    let rb = node_layout(b).unwrap();
    assert!((ra.x - 10.0).abs() < 0.5);
    assert!((rb.x - 115.0).abs() < 0.5);
    assert!((ra.width - 100.0).abs() < 0.5);
}

#[test]
fn text_measures_and_wraps() {
    let mut engine = TextEngine::new();
    let long = text("The quick brown fox jumps over the lazy dog repeatedly until it wraps");
    let root = column()
        .style(LayoutStyle::new().width(120.0))
        .child(long)
        .build();

    compute_layout(root, Size::new(120.0, 1000.0), &mut engine).unwrap();

    let rect = node_layout(long).unwrap();
    assert!(rect.width > 0.0);
    assert!(
        rect.width <= 120.5,
        "text width {} exceeded column",
        rect.width
    );
    assert!(
        rect.height > 20.0,
        "expected wrapped text to exceed one line, got {}",
        rect.height
    );
}

#[test]
fn text_style_changes_line_height() {
    let mut engine = TextEngine::new();
    let small = text_with_style("hello", TextStyle::new(12.0, 14.0));
    let large = text_with_style("hello", TextStyle::new(24.0, 36.0));
    let root = column()
        .style(LayoutStyle::new().width(200.0))
        .child(small)
        .child(large)
        .build();

    compute_layout(root, Size::new(200.0, 200.0), &mut engine).unwrap();

    let rs = node_layout(small).unwrap();
    let rl = node_layout(large).unwrap();
    assert!(rl.height > rs.height);
}

#[test]
fn layout_is_none_before_compute() {
    let node = text("x");
    assert!(node_layout(node).is_none());
}
