//! Accessibility tree snapshots for every kit component.
//!
//! The tree is built from public `role` / `aria_*` metadata. These snapshots
//! are the contract the accesskit bridge (M7b) maps onto platform nodes.

use zberg_core::{Element, a11y_tree, column, signal};
use zberg_kit::{
    Avatar, Badge, Banner, Button, Checkbox, Combobox, Field, IconButton, Radio, Select, Switch,
    Tabs, TextArea, TextInput, Toast, Tone, Variant,
};

fn snapshots() -> Vec<(&'static str, Element)> {
    let checked = signal(true);
    let off = signal(false);
    let radio = signal(1);
    let select = signal(1);
    let combobox = signal(0);
    let tabs = signal(0);

    vec![
        ("button", Button::new("Save").view()),
        (
            "button_disabled_loading",
            Button::new("Save")
                .variant(Variant::Danger)
                .disabled(true)
                .loading(true)
                .view(),
        ),
        ("icon_button", IconButton::new("...", "More actions").view()),
        (
            "text_input",
            TextInput::new("hello").label("Name").required(true).view(),
        ),
        (
            "text_input_invalid",
            TextInput::new("")
                .label("Email")
                .placeholder("you@example.com")
                .invalid(true)
                .view(),
        ),
        (
            "text_area",
            TextArea::new("draft").label("Notes").required(true).view(),
        ),
        ("checkbox", Checkbox::new("Accept terms", checked).view()),
        ("checkbox_off", Checkbox::new("Newsletter", off).view()),
        ("switch", Switch::new("Notifications", checked).view()),
        (
            "radio",
            Radio::new(&["Small", "Medium", "Large"], radio)
                .label("Size")
                .view(),
        ),
        (
            "select",
            Select::new(&["Alpha", "Beta", "Gamma"], select)
                .label("Letter")
                .view(),
        ),
        (
            "combobox",
            Combobox::new(
                vec!["Apple".into(), "Banana".into(), "Cherry".into()],
                combobox,
            )
            .label("Fruit")
            .view(),
        ),
        (
            "field",
            Field::new(
                "Email",
                TextInput::new("").label("Email").invalid(true).view(),
            )
            .hint("We never share it")
            .error("Email is required")
            .required(true)
            .view(),
        ),
        (
            "banner",
            Banner::new(Tone::Danger, "Failed to save")
                .title("Error")
                .view(),
        ),
        ("toast", Toast::new(Tone::Success, "Saved").view()),
        ("badge", Badge::new("New").tone(Tone::Success).view()),
        ("avatar", Avatar::new("AT").label("Atorline Team").view()),
        (
            "tabs",
            Tabs::new(&["Overview", "Activity", "Settings"], tabs).view(),
        ),
        (
            "stack",
            column()
                .child(Button::new("Save").view())
                .child(Checkbox::new("Accept terms", checked).view())
                .build(),
        ),
    ]
}

#[test]
fn a11y_snapshots() {
    let mut rendered = Vec::new();
    for (name, element) in snapshots() {
        rendered.push((name, a11y_tree(element).to_string()));
    }
    if std::env::var_os("DUMP").is_some() {
        for (name, tree) in &rendered {
            println!("### {name}\n{tree}");
        }
        return;
    }
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/a11y.snap");
    let actual = rendered
        .iter()
        .map(|(name, tree)| format!("### {name}\n{tree}"))
        .collect::<Vec<_>>()
        .join("\n\n")
        + "\n";
    if std::env::var_os("UPDATE_SNAPSHOT").is_some() {
        std::fs::write(&path, &actual).expect("write snapshot");
        return;
    }
    let expected = std::fs::read_to_string(&path).unwrap_or_else(|error| {
        panic!(
            "missing {}: {error}. Run UPDATE_SNAPSHOT=1 to generate",
            path.display()
        )
    });
    // Git on Windows may check the snapshot out with CRLF; normalize.
    let expected = expected.replace("\r\n", "\n");
    assert_eq!(
        actual, expected,
        "accessibility snapshots changed; run UPDATE_SNAPSHOT=1 and review the diff"
    );
}
