//! Facade smoke tests: re-exports are the same types, prelude is sufficient to
//! build and drive a view, and `RunOptions` chains.

use zberg::prelude::*;

fn accepts_core_signal(signal: zberg_core::Signal<u32>) -> u32 {
    signal.get()
}

#[test]
fn prelude_builds_an_interactive_view() {
    let clicks = signal(0);
    // Re-export, not wrapper: zberg::Signal is zberg_core::Signal.
    let handle: zberg::core::Signal<u32> = clicks;
    assert_eq!(accepts_core_signal(handle), 0);

    let clicks = handle;
    let view = column()
        .style(LayoutStyle::new().size(320.0, 120.0))
        .class("bg-surface p-4 gap-2")
        .child(text(format!("Clicked {} times", clicks.get())))
        .child(
            Button::new("Click me")
                .on_click(move || clicks.update(|value| *value += 1))
                .view(),
        )
        .build();

    let mut engine = zberg_render::text_engine();
    compute_layout(view, Size::new(320.0, 120.0), &mut engine).expect("layout");
    let targets = focusables(view);
    assert_eq!(targets.len(), 1);
    let rect = zberg::absolute_rect(targets[0]).expect("button rect");
    assert!(dispatch_click(
        view,
        rect.x + rect.width / 2.0,
        rect.y + rect.height / 2.0
    ));
    assert!(dispatch_key(targets[0], Key::Enter));
    assert_eq!(clicks.get(), 2);

    let tree = a11y_tree(view);
    assert!(tree.find(Role::Button, "Click me").is_some());
}

#[test]
fn text_edit_round_trip() {
    let input = TextInput::new("zberg").label("Name");
    let view = input.view();
    let mut engine = zberg_render::text_engine();
    compute_layout(
        column().child(view).build(),
        Size::new(320.0, 80.0),
        &mut engine,
    )
    .expect("layout");
    assert_eq!(input.text(), "zberg");
}

#[cfg(feature = "desktop")]
#[test]
fn run_options_chain() {
    let options = zberg::RunOptions::new()
        .title("Demo")
        .size(640, 480)
        .theme(Theme::dark());
    assert_eq!(options.title, "Demo");
    assert_eq!((options.width, options.height), (640, 480));
    let default = zberg::RunOptions::default();
    assert_eq!((default.width, default.height), (800, 600));
}
