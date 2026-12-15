use std::rc::Rc;

use zberg_core::{
    Element, LayoutStyle, ListWidget, Overlay, Size, TextEngine, children, column, compute_layout,
    dispatch_click, node_text, text,
};
use zberg_render::{RenderOptions, Renderer};
use zberg_style::Theme;
use zberg_test::Harness;

fn texts(element: Element, out: &mut Vec<String>) {
    if let Some(value) = node_text(element) {
        out.push(value);
    }
    for child in children(element) {
        texts(child, out);
    }
}

fn root_texts(harness: &Harness) -> Vec<String> {
    let mut out = Vec::new();
    texts(harness.root().unwrap(), &mut out);
    out
}

fn layout(root: Element, engine: &mut TextEngine) {
    compute_layout(root, Size::new(200.0, 200.0), engine).unwrap();
}

#[test]
fn list_and_overlay_run_on_frame_loop() {
    let list = Rc::new(ListWidget::new(
        20.0,
        40.0,
        |value: &u32| *value as u64,
        |value, selected| {
            let label = if selected {
                format!("{value}*")
            } else {
                format!("{value}")
            };
            text(label)
        },
    ));
    list.set_items((0..100).collect());

    let dialog = Overlay::new(1);
    let list_build = list.clone();
    let dialog_build = dialog.clone();
    let mut harness = Harness::new(move || {
        let trigger = column()
            .style(LayoutStyle::new().height(20.0))
            .on_click({
                let dialog = dialog_build.clone();
                move || dialog.open()
            })
            .child(text("Open"))
            .build();
        let main = column()
            .style(LayoutStyle::new().size(200.0, 100.0))
            .child(list_build.view())
            .child(trigger)
            .build();
        dialog_build.view(
            || main,
            |dialog| {
                let dialog = dialog.clone();
                column()
                    .class("bg-danger")
                    .style(LayoutStyle::new().size(100.0, 60.0))
                    .on_click(move || dialog.close())
                    .child(text("Close"))
                    .build()
            },
        )
    });

    let mut engine = TextEngine::new();
    let mut renderer = Renderer::new();
    let theme = Theme::light();

    // Initial frame: rows 0..2 visible, overlay closed.
    layout(harness.root().unwrap(), &mut engine);
    let texts0 = root_texts(&harness);
    assert_eq!(texts0, vec!["0", "1", "Open"]);

    // Click row 1 -> signal write -> frame rebuilds -> selected marker appears.
    assert!(dispatch_click(harness.root().unwrap(), 10.0, 30.0));
    assert_eq!(list.selected().get(), Some(1));
    assert!(harness.frame());
    layout(harness.root().unwrap(), &mut engine);
    assert_eq!(root_texts(&harness), vec!["0", "1*", "Open"]);

    // Click trigger -> overlay opens -> frame rebuilds -> portal painted above.
    assert!(dispatch_click(harness.root().unwrap(), 10.0, 50.0));
    assert!(harness.frame());
    layout(harness.root().unwrap(), &mut engine);
    assert_eq!(root_texts(&harness), vec!["0", "1*", "Open", "Close"]);
    let open_pix = renderer.render(
        harness.root().unwrap(),
        &theme,
        &RenderOptions::new(200, 100),
    );
    let pixel = open_pix.pixel(10, 10).unwrap();
    assert_eq!((pixel.red(), pixel.green(), pixel.blue()), (220, 38, 38));

    // Click overlay -> handler closes -> frame rebuilds -> portal gone.
    assert!(dispatch_click(harness.root().unwrap(), 10.0, 10.0));
    assert!(harness.frame());
    layout(harness.root().unwrap(), &mut engine);
    assert_eq!(root_texts(&harness), vec!["0", "1*", "Open"]);
    let closed_pix = renderer.render(
        harness.root().unwrap(),
        &theme,
        &RenderOptions::new(200, 100),
    );
    let pixel = closed_pix.pixel(10, 10).unwrap();
    assert_ne!((pixel.red(), pixel.green(), pixel.blue()), (220, 38, 38));
}
