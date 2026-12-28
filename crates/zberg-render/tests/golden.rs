//! Golden images for the dev renderer. Run with `UPDATE_GOLDEN=1` to regenerate.
//!
//! Baselines live in `tests/golden/` on macOS (the reference platform) and in
//! `tests/golden/linux` / `tests/golden/windows` elsewhere, because glyph
//! rasterization differs slightly across platforms.

use std::path::{Path, PathBuf};

use tiny_skia::Pixmap;
use zberg_core::{Size, TextEngine, TextStyle, column, compute_layout, text_with_style};
use zberg_render::{RenderOptions, Renderer};
use zberg_style::Theme;

struct Scene {
    name: &'static str,
    theme: Theme,
    width: u32,
    height: u32,
    states: Vec<zberg_style::State>,
}

#[test]
fn golden_images_match() {
    let update = std::env::var("UPDATE_GOLDEN").is_ok_and(|value| value == "1");
    let mut engine = TextEngine::new();
    let mut renderer = Renderer::new();

    for scene in scenes() {
        let root = match scene.name {
            "basic_light" => basic_light(),
            "typography" => typography(),
            "dark_panel" => dark_panel(),
            "hover_normal" | "hover_active" => hover(),
            other => panic!("unknown scene {other}"),
        };

        compute_layout(
            root,
            Size::new(scene.width as f32, scene.height as f32),
            &mut engine,
        )
        .expect("layout");

        let options = RenderOptions::new(scene.width, scene.height).states(&scene.states);
        let pixmap = renderer.render(root, &scene.theme, &options);
        let path = golden_path(scene.name);

        if update {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).expect("create golden dir");
            }
            pixmap.save_png(&path).expect("write golden");
            continue;
        }

        let golden = Pixmap::load_png(&path).unwrap_or_else(|error| {
            let actual = path.with_extension("actual.png");
            if let Some(parent) = actual.parent() {
                std::fs::create_dir_all(parent).expect("create golden dir");
            }
            pixmap.save_png(&actual).expect("write actual");
            panic!(
                "missing golden {}: {error}. Wrote {}; run UPDATE_GOLDEN=1",
                path.display(),
                actual.display()
            )
        });
        let diff = compare(&pixmap, &golden);
        if diff.max_delta > 2 || diff.pixels_over > 0 {
            let actual = path.with_extension("actual.png");
            pixmap.save_png(&actual).expect("write actual");
            panic!(
                "{} mismatch: max delta {}, {} pixels over 2/255; wrote {}",
                scene.name,
                diff.max_delta,
                diff.pixels_over,
                actual.display()
            );
        }
    }
}

struct Diff {
    max_delta: u32,
    pixels_over: usize,
}

fn compare(actual: &Pixmap, golden: &Pixmap) -> Diff {
    assert_eq!(actual.width(), golden.width(), "width mismatch");
    assert_eq!(actual.height(), golden.height(), "height mismatch");
    let mut max_delta = 0;
    let mut pixels_over = 0;
    for (a, b) in actual
        .data()
        .as_chunks::<4>()
        .0
        .iter()
        .zip(golden.data().as_chunks::<4>().0.iter())
    {
        let mut over = false;
        for channel in 0..3 {
            let delta = a[channel].abs_diff(b[channel]) as u32;
            max_delta = max_delta.max(delta);
            if delta > 2 {
                over = true;
            }
        }
        if over {
            pixels_over += 1;
        }
    }
    Diff {
        max_delta,
        pixels_over,
    }
}

fn golden_path(name: &str) -> PathBuf {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden");
    let dir = if cfg!(target_os = "macos") {
        base
    } else {
        base.join(std::env::consts::OS)
    };
    dir.join(format!("{name}.png"))
}

fn scenes() -> Vec<Scene> {
    vec![
        Scene {
            name: "basic_light",
            theme: Theme::light(),
            width: 320,
            height: 200,
            states: Vec::new(),
        },
        Scene {
            name: "typography",
            theme: Theme::light(),
            width: 320,
            height: 224,
            states: Vec::new(),
        },
        Scene {
            name: "dark_panel",
            theme: Theme::dark(),
            width: 320,
            height: 224,
            states: Vec::new(),
        },
        Scene {
            name: "hover_normal",
            theme: Theme::light(),
            width: 288,
            height: 160,
            states: Vec::new(),
        },
        Scene {
            name: "hover_active",
            theme: Theme::light(),
            width: 288,
            height: 160,
            states: vec![zberg_style::State::Hover],
        },
    ]
}

fn basic_light() -> zberg_core::Element {
    let accent = column().class("w-full h-10 rounded-md bg-accent").build();
    let raised = column()
        .class("w-full h-10 rounded-md bg-surface-raised border border-strong")
        .build();
    column()
        .class("w-80 h-48 p-4 gap-3 bg-surface")
        .child(accent)
        .child(raised)
        .build()
}

fn typography() -> zberg_core::Element {
    let title = text_with_style("Zberg", TextStyle::new(24.0, 32.0).weight(700));
    let subtitle = text_with_style(
        "Native Rust UI toolkit",
        TextStyle::new(14.0, 20.0).weight(500),
    );
    let body = text_with_style(
        "The quick brown fox jumps over the lazy dog. This paragraph wraps inside the available width and tests line breaking.",
        TextStyle::new(13.0, 19.0),
    );
    let muted = column().class("text-muted").child(body).build();

    column()
        .class("w-80 h-56 p-4 gap-2 bg-surface")
        .child(title)
        .child(subtitle)
        .child(muted)
        .build()
}

fn dark_panel() -> zberg_core::Element {
    let title = text_with_style("Dark panel", TextStyle::new(20.0, 28.0).weight(600));
    let body = text_with_style(
        "Raised surface with a border, radius, and muted copy.",
        TextStyle::new(13.0, 19.0),
    );
    let muted = column().class("text-muted").child(body).build();
    let panel = column()
        .class("w-full p-4 gap-2 rounded-xl bg-surface-raised border border-strong")
        .child(title)
        .child(muted)
        .build();

    column()
        .class("w-80 h-56 p-6 bg-surface")
        .child(panel)
        .build()
}

fn hover() -> zberg_core::Element {
    let label = text_with_style("Hover me", TextStyle::new(14.0, 20.0));
    let panel = column()
        .class("w-64 h-32 p-4 rounded-lg bg-surface-raised hover:bg-surface-active border border-strong")
        .child(label)
        .build();
    column()
        .class("w-72 h-40 p-4 bg-surface")
        .child(panel)
        .build()
}
