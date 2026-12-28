//! The "cargo add zberg + 10 lines" example.
//!
//! Run: `cargo run -p zberg --example hello`

use zberg::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let clicks = signal(0);
    zberg::run(move || {
        column()
            .class("bg-surface p-8 gap-4")
            .child(text(format!("Clicked {} times", clicks.get())))
            .child(
                Button::new("Click me")
                    .on_click(move || clicks.update(|value| *value += 1))
                    .view(),
            )
            .build()
    })
}
