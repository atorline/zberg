use std::cell::Cell;
use std::rc::Rc;

use zberg_core::{LayoutStyle, Size, TextEngine, column, compute_layout, dispatch_click, portal};
use zberg_render::{RenderOptions, Renderer};
use zberg_style::Theme;

fn layout(root: zberg_core::Element, w: f32, h: f32) {
    let mut engine = TextEngine::new();
    compute_layout(root, Size::new(w, h), &mut engine).unwrap();
}

#[test]
fn overflow_hidden_clips_children() {
    let child = column().class("w-20 h-20 bg-accent").build();
    let clipped = column()
        .class("w-10 h-10 overflow-hidden")
        .child(child)
        .build();
    let root = column()
        .style(LayoutStyle::new().size(100.0, 100.0))
        .child(clipped)
        .build();
    layout(root, 100.0, 100.0);
    let pixmap = Renderer::new().render(root, &Theme::light(), &RenderOptions::new(100, 100));

    let inside = pixmap.pixel(10, 10).unwrap();
    assert_eq!((inside.red(), inside.green(), inside.blue()), (79, 70, 229));
    let outside = pixmap.pixel(60, 10).unwrap();
    assert_eq!(
        (outside.red(), outside.green(), outside.blue()),
        (255, 255, 255)
    );
}

#[test]
fn portal_paints_above_main_and_wins_clicks() {
    let main_clicks = Rc::new(Cell::new(0));
    let overlay_clicks = Rc::new(Cell::new(0));
    let main_c = main_clicks.clone();
    let overlay_c = overlay_clicks.clone();

    let main = column()
        .class("bg-accent")
        .style(LayoutStyle::new().size(100.0, 100.0))
        .on_click(move || main_c.set(main_c.get() + 1))
        .build();
    let overlay = column()
        .class("bg-danger")
        .style(LayoutStyle::new().size(50.0, 50.0))
        .on_click(move || overlay_c.set(overlay_c.get() + 1))
        .build();
    let root = column()
        .style(LayoutStyle::new().size(200.0, 200.0))
        .child(main)
        .child(portal(overlay))
        .build();
    layout(root, 200.0, 200.0);

    let pixmap = Renderer::new().render(root, &Theme::light(), &RenderOptions::new(200, 200));
    let overlap = pixmap.pixel(10, 10).unwrap();
    assert_eq!(
        (overlap.red(), overlap.green(), overlap.blue()),
        (220, 38, 38)
    );

    assert!(dispatch_click(root, 10.0, 10.0));
    assert_eq!((overlay_clicks.get(), main_clicks.get()), (1, 0));
    assert!(dispatch_click(root, 75.0, 75.0));
    assert_eq!((overlay_clicks.get(), main_clicks.get()), (1, 1));
}
