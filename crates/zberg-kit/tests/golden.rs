//! Golden images for every kit component in three themes.
//!
//! Each image is a three-panel strip: light, dark, high contrast. Panels are
//! 360px wide. Run with `UPDATE_GOLDEN=1` to regenerate. macOS baselines live
//! in `tests/golden/`; Linux and Windows baselines live in `tests/golden/linux`
//! and `tests/golden/windows` because glyph rasterization differs slightly.

use std::path::{Path, PathBuf};

use tiny_skia::{Pixmap, PixmapPaint, Transform};
use zberg_core::{Element, LayoutStyle, Size, column, compute_layout, row, signal};
use zberg_kit::{
    Avatar, Badge, Banner, Button, Checkbox, Combobox, ControlSize, Field, IconButton, Radio,
    Select, Switch, Tabs, TextArea, TextInput, Toast, Tone, Variant,
};
use zberg_render::{RenderOptions, Renderer};
use zberg_style::{State, Theme};

const PANEL_WIDTH: u32 = 360;

struct Scene {
    name: &'static str,
    height: u32,
    states: &'static [State],
    build: fn() -> Element,
}

fn page(height: u32) -> zberg_core::Container {
    column()
        .style(LayoutStyle::new().size(PANEL_WIDTH as f32, height as f32))
        .class("bg-surface p-4 gap-2")
}

fn scenes() -> Vec<Scene> {
    vec![
        Scene {
            name: "button",
            height: 300,
            states: &[],
            build: || {
                let row1 = row()
                    .class("gap-2")
                    .child(Button::new("Primary").view())
                    .child(Button::new("Secondary").variant(Variant::Secondary).view())
                    .build();
                let row2 = row()
                    .class("gap-2")
                    .child(Button::new("Ghost").variant(Variant::Ghost).view())
                    .child(Button::new("Danger").variant(Variant::Danger).view())
                    .build();
                let row3 = row()
                    .class("gap-2")
                    .child(Button::new("Small").size(ControlSize::Sm).view())
                    .child(Button::new("Medium").size(ControlSize::Md).view())
                    .build();
                let row4 = row()
                    .class("gap-2")
                    .child(Button::new("Large").size(ControlSize::Lg).view())
                    .child(Button::new("Disabled").disabled(true).view())
                    .child(
                        Button::new("Save")
                            .loading(true)
                            .size(ControlSize::Sm)
                            .view(),
                    )
                    .build();
                page(300)
                    .child(row1)
                    .child(row2)
                    .child(row3)
                    .child(row4)
                    .build()
            },
        },
        Scene {
            name: "icon_button",
            height: 150,
            states: &[],
            build: || {
                let tones = row()
                    .class("gap-2")
                    .child(IconButton::new("+", "Add").variant(Variant::Primary).view())
                    .child(IconButton::new("...", "More").view())
                    .child(IconButton::new("x", "Close").variant(Variant::Ghost).view())
                    .build();
                page(150)
                    .child(tones)
                    .child(
                        row()
                            .class("gap-2")
                            .child(
                                IconButton::new("!", "Alert")
                                    .variant(Variant::Danger)
                                    .view(),
                            )
                            .child(
                                IconButton::new("+", "Add small")
                                    .size(ControlSize::Sm)
                                    .view(),
                            )
                            .child(
                                IconButton::new("+", "Add large")
                                    .size(ControlSize::Lg)
                                    .view(),
                            )
                            .child(IconButton::new("+", "Disabled").disabled(true).view())
                            .build(),
                    )
                    .build()
            },
        },
        Scene {
            name: "text_input",
            height: 200,
            states: &[],
            build: || {
                page(200)
                    .child(TextInput::new("hello").label("Name").view())
                    .child(
                        TextInput::new("")
                            .label("Email")
                            .placeholder("you@example.com")
                            .view(),
                    )
                    .child(
                        TextInput::new("not-an-email")
                            .label("Email")
                            .invalid(true)
                            .view(),
                    )
                    .child(
                        TextInput::new("locked")
                            .label("Locked")
                            .disabled(true)
                            .view(),
                    )
                    .build()
            },
        },
        Scene {
            name: "text_area",
            height: 250,
            states: &[],
            build: || {
                page(250)
                    .child(TextArea::new("First line").label("Notes").view())
                    .child(
                        TextArea::new("")
                            .label("Empty area")
                            .placeholder("Write here")
                            .view(),
                    )
                    .build()
            },
        },
        Scene {
            name: "checkbox",
            height: 170,
            states: &[],
            build: || {
                let on = signal(true);
                let off = signal(false);
                let locked = signal(true);
                page(170)
                    .child(Checkbox::new("Accept terms", on).view())
                    .child(Checkbox::new("Subscribe", off).view())
                    .child(Checkbox::new("Disabled on", locked).disabled(true).view())
                    .build()
            },
        },
        Scene {
            name: "radio",
            height: 140,
            states: &[],
            build: || {
                let selected = signal(1);
                page(140)
                    .child(
                        Radio::new(&["Small", "Medium", "Large"], selected)
                            .label("Size")
                            .view(),
                    )
                    .build()
            },
        },
        Scene {
            name: "switch",
            height: 150,
            states: &[],
            build: || {
                let on = signal(true);
                let off = signal(false);
                page(150)
                    .child(Switch::new("Notifications", on).view())
                    .child(Switch::new("Auto update", off).view())
                    .child(Switch::new("Locked", on).disabled(true).view())
                    .build()
            },
        },
        Scene {
            name: "select",
            height: 130,
            states: &[],
            build: || {
                let selected = signal(1);
                let locked = signal(0);
                page(130)
                    .child(
                        Select::new(&["Alpha", "Beta", "Gamma"], selected)
                            .label("Letter")
                            .view(),
                    )
                    .child(
                        Select::new(&["One", "Two"], locked)
                            .label("Locked")
                            .disabled(true)
                            .view(),
                    )
                    .build()
            },
        },
        Scene {
            name: "combobox",
            height: 130,
            states: &[],
            build: || {
                let selected = signal(0);
                let locked = signal(1);
                page(130)
                    .child(
                        Combobox::new(
                            vec!["Apple".into(), "Banana".into(), "Cherry".into()],
                            selected,
                        )
                        .label("Fruit")
                        .view(),
                    )
                    .child(
                        Combobox::new(vec!["One".into(), "Two".into()], locked)
                            .label("Locked")
                            .disabled(true)
                            .view(),
                    )
                    .build()
            },
        },
        Scene {
            name: "field",
            height: 250,
            states: &[],
            build: || {
                page(250)
                    .child(
                        Field::new("Email", TextInput::new("a@b.co").label("Email").view())
                            .hint("We never share it")
                            .required(true)
                            .view(),
                    )
                    .child(
                        Field::new(
                            "Password",
                            TextInput::new("").label("Password").invalid(true).view(),
                        )
                        .error("Password is required")
                        .required(true)
                        .view(),
                    )
                    .build()
            },
        },
        Scene {
            name: "banner",
            height: 290,
            states: &[],
            build: || {
                page(290)
                    .child(Banner::new(Tone::Info, "A new version is available").view())
                    .child(Banner::new(Tone::Success, "Changes saved").view())
                    .child(Banner::new(Tone::Warning, "Storage almost full").view())
                    .child(
                        Banner::new(Tone::Danger, "Failed to save")
                            .title("Error")
                            .view(),
                    )
                    .build()
            },
        },
        Scene {
            name: "tabs",
            height: 110,
            states: &[],
            build: || {
                let selected = signal(0);
                page(110)
                    .child(Tabs::new(&["Overview", "Activity", "Settings"], selected).view())
                    .build()
            },
        },
        Scene {
            name: "badge",
            height: 100,
            states: &[],
            build: || {
                page(100)
                    .child(
                        row()
                            .class("gap-2")
                            .child(Badge::new("Info").view())
                            .child(Badge::new("Success").tone(Tone::Success).view())
                            .child(Badge::new("Warning").tone(Tone::Warning).view())
                            .child(Badge::new("Danger").tone(Tone::Danger).view())
                            .build(),
                    )
                    .build()
            },
        },
        Scene {
            name: "avatar",
            height: 110,
            states: &[],
            build: || {
                page(110)
                    .child(
                        row()
                            .class("gap-2")
                            .child(
                                Avatar::new("AT")
                                    .label("Atorline")
                                    .size(ControlSize::Sm)
                                    .view(),
                            )
                            .child(Avatar::new("AT").label("Atorline").view())
                            .child(
                                Avatar::new("AT")
                                    .label("Atorline")
                                    .size(ControlSize::Lg)
                                    .view(),
                            )
                            .build(),
                    )
                    .build()
            },
        },
        Scene {
            name: "toast",
            height: 130,
            states: &[],
            build: || {
                page(130)
                    .child(Toast::new(Tone::Success, "Saved to workspace").view())
                    .child(Toast::new(Tone::Warning, "Unsaved changes").view())
                    .build()
            },
        },
        Scene {
            name: "focus_visible",
            height: 200,
            states: &[State::FocusVisible],
            build: || {
                let checked = signal(true);
                let tabs = signal(0);
                page(200)
                    .child(
                        row()
                            .class("gap-2")
                            .child(Button::new("Primary").view())
                            .child(Button::new("Secondary").variant(Variant::Secondary).view())
                            .build(),
                    )
                    .child(TextInput::new("focused").label("Name").view())
                    .child(Checkbox::new("Accept terms", checked).view())
                    .child(Tabs::new(&["Overview", "Activity"], tabs).view())
                    .build()
            },
        },
    ]
}

#[test]
fn golden_images_match() {
    let update = std::env::var("UPDATE_GOLDEN").is_ok_and(|value| value == "1");
    let themes = [Theme::light(), Theme::dark(), Theme::high_contrast()];
    let mut engine = zberg_render::text_engine();
    let mut renderer = Renderer::new();

    for scene in scenes() {
        let mut strip =
            Pixmap::new(PANEL_WIDTH * themes.len() as u32, scene.height).expect("strip");
        for (index, theme) in themes.iter().enumerate() {
            let root = (scene.build)();
            compute_layout(
                root,
                Size::new(PANEL_WIDTH as f32, scene.height as f32),
                &mut engine,
            )
            .expect("layout");
            let options = RenderOptions::new(PANEL_WIDTH, scene.height).states(scene.states);
            let panel = renderer.render(root, theme, &options);
            strip.draw_pixmap(
                (index as u32 * PANEL_WIDTH) as i32,
                0,
                panel.as_ref(),
                &PixmapPaint::default(),
                Transform::identity(),
                None,
            );
        }
        let path = golden_path(scene.name);
        if update {
            pixmap_to_png(&strip, &path);
            continue;
        }
        let golden = Pixmap::load_png(&path).unwrap_or_else(|error| {
            let actual = path.with_extension("actual.png");
            if let Some(parent) = actual.parent() {
                std::fs::create_dir_all(parent).expect("create golden dir");
            }
            strip.save_png(&actual).expect("write actual");
            panic!(
                "missing golden {}: {error}. Wrote {}; run UPDATE_GOLDEN=1",
                path.display(),
                actual.display()
            )
        });
        let diff = compare(&strip, &golden);
        if diff.max_delta > 2 || diff.pixels_over > 0 {
            let actual = path.with_extension("actual.png");
            strip.save_png(&actual).expect("write actual");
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

fn pixmap_to_png(pixmap: &Pixmap, path: &Path) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("create golden dir");
    }
    pixmap.save_png(path).expect("write golden");
}
