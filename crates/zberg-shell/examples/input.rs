use std::cell::RefCell;
use std::rc::Rc;

use zberg_core::{LayoutStyle, MenuWidget, TextInput, column, text};
use zberg_shell::{ShellOptions, run};
use zberg_style::Theme;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = TextInput::new("hello");
    let menu = MenuWidget::new(vec!["Alpha".into(), "Beta".into(), "Gamma".into()]);
    let picked = Rc::new(RefCell::new(None::<usize>));
    let picked_build = picked.clone();

    let build = move || {
        let slot = picked_build.clone();
        let menu_view = menu.view(move |index| *slot.borrow_mut() = Some(index));
        let label = match *picked.borrow() {
            Some(index) => format!("Selected item: {index}"),
            None => "Selected item: none".to_string(),
        };
        let open = column()
            .style(LayoutStyle::new().height(28.0))
            .class("bg-accent px-3 rounded-md")
            .on_click({
                let menu = menu.clone();
                move || menu.open()
            })
            .child(text("Open menu"))
            .build();
        column()
            .style(LayoutStyle::new().size(380.0, 260.0))
            .class("bg-surface p-4 gap-3")
            .child(input.view())
            .child(open)
            .child(menu_view)
            .child(text(label))
            .build()
    };

    run(
        build,
        ShellOptions {
            title: "Zberg — input demo (Tab to move focus)".into(),
            width: 380,
            height: 260,
            theme: Theme::light(),
        },
    )
}
