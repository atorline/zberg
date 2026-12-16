use std::rc::Rc;

use zberg_core::{LayoutStyle, ListWidget, Overlay, column, text};
use zberg_shell::{ShellOptions, run};
use zberg_style::Theme;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let list = Rc::new(ListWidget::new(
        24.0,
        96.0,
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
    list.set_items((0..1000).collect());

    let dialog = Overlay::new(1);
    let list_build = list.clone();
    let dialog_build = dialog.clone();

    let build = move || {
        let trigger = column()
            .style(LayoutStyle::new().height(28.0))
            .class("bg-accent px-3 rounded-md")
            .on_click({
                let dialog = dialog_build.clone();
                move || dialog.open()
            })
            .child(text("Open dialog"))
            .build();
        let main = column()
            .style(LayoutStyle::new().size(360.0, 240.0))
            .class("bg-surface p-4 gap-2")
            .child(list_build.view())
            .child(trigger)
            .build();
        dialog_build.view(
            || main,
            |dialog| {
                let dialog = dialog.clone();
                column()
                    .style(LayoutStyle::new().size(160.0, 80.0))
                    .class("bg-danger p-4 rounded-lg")
                    .on_click(move || dialog.close())
                    .child(text("Click to close"))
                    .build()
            },
        )
    };

    run(
        build,
        ShellOptions {
            title: "Zberg — M7a shell demo".into(),
            width: 360,
            height: 240,
            theme: Theme::light(),
        },
    )
}
