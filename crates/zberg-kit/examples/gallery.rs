//! Interactive gallery of every kit component, variant, and state.
//!
//! Run: `cargo run -p zberg-kit --example gallery`
//! Tab moves focus, Shift+Tab reverses, Enter/Space activates, arrows move
//! selection in radio/select/tabs, Escape closes the dialog.

use zberg_core::{LayoutStyle, Overlay, column, row, signal, text};
use zberg_kit::{
    Avatar, Badge, Banner, Button, Checkbox, Combobox, ControlSize, Field, IconButton, Radio,
    Select, Switch, Tabs, TextArea, TextInput, Toast, Tone, Variant,
};
use zberg_shell::{ShellOptions, run};
use zberg_style::Theme;

fn heading(label: &str) -> zberg_core::Element {
    column()
        .class("text-default font-semibold")
        .child(text(label.to_string()))
        .build()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let accept = signal(true);
    let newsletter = signal(false);
    let plan = signal(1);
    let tab = signal(1);
    let fruit_index = signal(0);
    let saved = signal(false);

    let name = TextInput::new("Ada Lovelace").label("Name").required(true);
    let email = TextInput::new("")
        .label("Email")
        .placeholder("you@example.com")
        .invalid(true);
    let notes = TextArea::new("").label("Notes").placeholder("Write a note");
    let fruit = Combobox::new(
        vec!["Apple".into(), "Banana".into(), "Cherry".into()],
        fruit_index,
    )
    .label("Fruit");
    let plan_select = Select::new(&["Starter", "Pro", "Team"], plan).label("Plan");
    let dialog = Overlay::new(1);

    let build_name = name.clone();
    let build_email = email.clone();
    let build_notes = notes.clone();
    let build_fruit = fruit.clone();
    let build_select = plan_select.clone();
    let build_dialog = dialog.clone();

    let build = move || {
        let mut left = column().class("gap-3").child(heading("Buttons")).child(
            row()
                .class("gap-2")
                .child(
                    Button::new("Primary")
                        .on_click(move || saved.set(true))
                        .view(),
                )
                .child(Button::new("Secondary").variant(Variant::Secondary).view())
                .child(Button::new("Ghost").variant(Variant::Ghost).view())
                .child(Button::new("Danger").variant(Variant::Danger).view())
                .build(),
        );
        left = left.child(
            row()
                .class("gap-2")
                .child(Button::new("Small").size(ControlSize::Sm).view())
                .child(Button::new("Medium").size(ControlSize::Md).view())
                .child(Button::new("Large").size(ControlSize::Lg).view())
                .child(Button::new("Disabled").disabled(true).view())
                .child(
                    Button::new("Save")
                        .loading(true)
                        .size(ControlSize::Sm)
                        .view(),
                )
                .build(),
        );
        left = left.child(
            row()
                .class("gap-2")
                .child(IconButton::new("+", "Add").variant(Variant::Primary).view())
                .child(IconButton::new("...", "More actions").view())
                .child(IconButton::new("x", "Close").variant(Variant::Ghost).view())
                .build(),
        );
        left = left
            .child(heading("Inputs"))
            .child(
                Field::new("Name", build_name.view())
                    .hint("As shown on your profile")
                    .required(true)
                    .view(),
            )
            .child(
                Field::new("Email", build_email.view())
                    .error("Email is required")
                    .required(true)
                    .view(),
            )
            .child(
                Field::new("Fruit", build_fruit.view())
                    .hint("Type or press Down")
                    .view(),
            )
            .child(
                Field::new("Notes", build_notes.view())
                    .hint("Optional")
                    .view(),
            );
        left = left
            .child(heading("Selection"))
            .child(Checkbox::new("Accept terms", accept).view())
            .child(Checkbox::new("Subscribe to newsletter", newsletter).view())
            .child(Switch::new("Notifications", accept).view())
            .child(
                Radio::new(&["Small", "Medium", "Large"], plan)
                    .label("Size")
                    .view(),
            )
            .child(build_select.view());

        let mut right = column()
            .class("gap-3")
            .child(heading("Tabs"))
            .child(Tabs::new(&["Overview", "Activity", "Settings"], tab).view());
        let tab_label = match tab.get() {
            0 => "Overview panel: everything at a glance",
            1 => "Activity panel: recent changes",
            _ => "Settings panel: preferences",
        };
        right = right
            .child(text(tab_label))
            .child(heading("Banners"))
            .child(Banner::new(Tone::Info, "A new version is available").view())
            .child(Banner::new(Tone::Success, "Changes saved").view())
            .child(Banner::new(Tone::Warning, "Storage almost full").view())
            .child(
                Banner::new(Tone::Danger, "Failed to save")
                    .title("Error")
                    .view(),
            )
            .child(heading("Badges and avatars"))
            .child(
                row()
                    .class("gap-2")
                    .child(Badge::new("Info").view())
                    .child(Badge::new("Success").tone(Tone::Success).view())
                    .child(Badge::new("Warning").tone(Tone::Warning).view())
                    .child(Badge::new("Danger").tone(Tone::Danger).view())
                    .build(),
            )
            .child(
                row()
                    .class("gap-2")
                    .child(
                        Avatar::new("AT")
                            .label("Atorline Team")
                            .size(ControlSize::Sm)
                            .view(),
                    )
                    .child(Avatar::new("AT").label("Atorline Team").view())
                    .child(
                        Avatar::new("AT")
                            .label("Atorline Team")
                            .size(ControlSize::Lg)
                            .view(),
                    )
                    .build(),
            )
            .child(heading("Toasts"))
            .child(Toast::new(Tone::Success, "Saved to workspace").view())
            .child(Toast::new(Tone::Warning, "Unsaved changes").view())
            .child(
                row()
                    .class("gap-2")
                    .child(
                        Button::new("Open dialog")
                            .variant(Variant::Secondary)
                            .on_click({
                                let dialog = build_dialog.clone();
                                move || dialog.open()
                            })
                            .view(),
                    )
                    .build(),
            );
        if saved.get() {
            right = right.child(Toast::new(Tone::Success, "Action triggered").view());
        }

        let main = row()
            .style(LayoutStyle::new().size(980.0, 680.0))
            .class("bg-surface p-4 gap-4")
            .child(left.build())
            .child(right.build())
            .build();

        build_dialog.view(
            || main,
            |dialog| {
                let cancel = dialog.clone();
                let save = dialog.clone();
                column()
                    .style(LayoutStyle::new().size(340.0, 150.0))
                    .class("bg-surface-raised border border-strong rounded-lg p-4 gap-3")
                    .role(zberg_core::Role::Group)
                    .aria_label("Confirm save")
                    .aria_modal(true)
                    .child(heading("Save changes?"))
                    .child(text("Your edits will be kept on this device."))
                    .child(
                        row()
                            .class("gap-2")
                            .child(
                                Button::new("Cancel")
                                    .variant(Variant::Secondary)
                                    .on_click(move || cancel.close())
                                    .view(),
                            )
                            .child(
                                Button::new("Save")
                                    .on_click(move || {
                                        saved.set(true);
                                        save.close();
                                    })
                                    .view(),
                            )
                            .build(),
                    )
                    .build()
            },
        )
    };

    run(
        build,
        ShellOptions {
            title: "Zberg — component gallery".into(),
            width: 980,
            height: 680,
            theme: Theme::light(),
        },
    )
}
