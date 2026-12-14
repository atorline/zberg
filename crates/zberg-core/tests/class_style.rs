#![cfg(feature = "text")]

use zberg_core::{LayoutStyle, Size, TextEngine, column, compute_layout, node_layout, node_style};
use zberg_style::{Theme, Token};

#[test]
fn classes_drive_layout_and_visual_tokens() {
    let a = column().style(LayoutStyle::new().size(20.0, 20.0)).build();
    let b = column().style(LayoutStyle::new().size(20.0, 20.0)).build();
    let root = column()
        .class("p-4 gap-2 w-40 bg-surface text-muted")
        .child(a)
        .child(b)
        .build();

    let mut engine = TextEngine::new();
    compute_layout(root, Size::new(500.0, 500.0), &mut engine).unwrap();

    let rect = node_layout(root).unwrap();
    assert!((rect.width - 160.0).abs() < 0.5);
    let ra = node_layout(a).unwrap();
    let rb = node_layout(b).unwrap();
    assert!((ra.x - 16.0).abs() < 0.5);
    assert!((rb.x - 16.0).abs() < 0.5);
    assert!((rb.y - 44.0).abs() < 0.5);

    let style = node_style(root).expect("class style");
    let theme = Theme::dark();
    let resolved = style.resolve(&theme, &[]);
    assert_eq!(resolved.background, Some(theme.color(Token::Surface)));
    assert_eq!(resolved.text, Some(theme.color(Token::TextMuted)));
}

#[test]
fn class_style_is_removed_with_the_node_scope() {
    use zberg_core::{create_scope, dispose_scope, with_scope};

    let scope = create_scope();
    let node = with_scope(scope, || column().class("bg-accent").build());
    assert!(node_style(node).is_some());
    dispose_scope(scope);
    assert!(node_style(node).is_none());
}
