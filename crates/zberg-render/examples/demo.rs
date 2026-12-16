use std::path::{Path, PathBuf};
use std::rc::Rc;

use zberg_core::{
    LayoutStyle, ListWidget, Overlay, Size, TextEngine, column, compute_layout, dispatch_click,
    text,
};
use zberg_render::{RenderOptions, Renderer};
use zberg_style::Theme;
use zberg_test::Harness;

fn frame(
    harness: &Harness,
    engine: &mut TextEngine,
    renderer: &mut Renderer,
    theme: &Theme,
    name: &str,
    out: &Path,
) {
    let root = harness.root().unwrap();
    compute_layout(root, Size::new(200.0, 140.0), engine).unwrap();
    let pixmap = renderer.render(root, theme, &RenderOptions::new(200, 140));
    let path = out.join(name);
    pixmap.save_png(&path).unwrap();
    println!("{}", path.display());
}

fn main() {
    let out = PathBuf::from("target/demo");
    std::fs::create_dir_all(&out).unwrap();

    let list = Rc::new(ListWidget::new(
        24.0,
        72.0,
        |value: &u32| *value as u64,
        |value, selected| {
            let class = if selected {
                "bg-accent text-inverse px-3"
            } else {
                "bg-surface text-default px-3"
            };
            column()
                .style(LayoutStyle::new().height(24.0).flex_shrink(0.0))
                .class(class)
                .child(text(format!("#{value:03}")))
                .build()
        },
    ));
    list.set_items((0..100).collect());

    let dialog = Overlay::new(1);
    let list_build = list.clone();
    let dialog_build = dialog.clone();
    let mut harness = Harness::new(move || {
        let trigger = column()
            .class("bg-accent px-3 rounded-md")
            .style(LayoutStyle::new().height(28.0))
            .on_click({
                let dialog = dialog_build.clone();
                move || dialog.open()
            })
            .child(text("Open dialog"))
            .build();
        let main = column()
            .style(LayoutStyle::new().size(200.0, 140.0))
            .class("bg-surface p-3 gap-2")
            .child(list_build.view())
            .child(trigger)
            .build();
        dialog_build.view(
            || main,
            |dialog| {
                let dialog = dialog.clone();
                column()
                    .class("bg-danger p-4 rounded-lg")
                    .style(LayoutStyle::new().size(140.0, 72.0))
                    .on_click(move || dialog.close())
                    .child(text("Click to close"))
                    .build()
            },
        )
    });

    let mut engine = TextEngine::new();
    let mut renderer = Renderer::new();
    let theme = Theme::light();

    frame(
        &harness,
        &mut engine,
        &mut renderer,
        &theme,
        "01-list.png",
        &out,
    );

    dispatch_click(harness.root().unwrap(), 20.0, 48.0);
    harness.frame();
    frame(
        &harness,
        &mut engine,
        &mut renderer,
        &theme,
        "02-selected.png",
        &out,
    );

    dispatch_click(harness.root().unwrap(), 20.0, 104.0);
    harness.frame();
    frame(
        &harness,
        &mut engine,
        &mut renderer,
        &theme,
        "03-overlay.png",
        &out,
    );
}
