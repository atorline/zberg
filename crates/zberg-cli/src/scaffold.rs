//! Project scaffolding for `zberg new`.

use std::path::PathBuf;

pub struct NewOptions {
    pub path: PathBuf,
    pub name: Option<String>,
    pub zberg_path: Option<PathBuf>,
}

pub struct Created {
    pub name: String,
    pub root: PathBuf,
}

pub fn create_project(options: &NewOptions) -> Result<Created, String> {
    let root = &options.path;
    if root.exists() {
        let empty = std::fs::read_dir(root)
            .map_err(|error| format!("cannot read {}: {error}", root.display()))?
            .next()
            .is_none();
        if !empty {
            return Err(format!(
                "{} already exists and is not empty",
                root.display()
            ));
        }
    }
    let name = match &options.name {
        Some(name) => name.clone(),
        None => root
            .file_name()
            .and_then(|name| name.to_str())
            .map(|name| name.to_ascii_lowercase())
            .ok_or("cannot infer a crate name from the path; pass --name")?,
    };
    validate_name(&name)?;
    let zberg_dependency = match &options.zberg_path {
        Some(path) => {
            let absolute = std::fs::canonicalize(path)
                .map_err(|error| format!("--zberg-path {}: {error}", path.display()))?;
            format!("zberg = {{ path = {:?} }}", absolute.to_string_lossy())
        }
        None => "zberg = \"0.2\"".to_string(),
    };

    std::fs::create_dir_all(root.join("src"))
        .map_err(|error| format!("cannot create {}: {error}", root.display()))?;
    write(
        root.join("Cargo.toml"),
        &cargo_toml(&name, &zberg_dependency),
    )?;
    write(root.join("src/main.rs"), &main_rs(&name))?;
    write(root.join("README.md"), &readme(&name))?;
    write(root.join(".gitignore"), "/target\n")?;
    Ok(Created {
        name,
        root: root.clone(),
    })
}

fn validate_name(name: &str) -> Result<(), String> {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return Err("crate name cannot be empty".into());
    };
    if !first.is_ascii_alphabetic() {
        return Err(format!("crate name `{name}` must start with a letter"));
    }
    if !chars.all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return Err(format!(
            "crate name `{name}` may only contain letters, digits, `-`, and `_`"
        ));
    }
    Ok(())
}

fn cargo_toml(name: &str, zberg_dependency: &str) -> String {
    format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n{zberg_dependency}\n"
    )
}

fn main_rs(name: &str) -> String {
    format!(
        r#"use zberg::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {{
    let clicks = signal(0);
    zberg::run_with(
        move || {{
            column()
                .style(LayoutStyle::new().size(480.0, 220.0))
                .class("bg-surface p-8 gap-4")
                .child(text(format!("{name}: clicked {{}} times", clicks.get())))
                .child(
                    Button::new("Click me")
                        .on_click(move || clicks.update(|value| *value += 1))
                        .view(),
                )
                .build()
        }},
        zberg::RunOptions::new().title("{name}").size(480, 220),
    )
}}
"#
    )
}

fn readme(name: &str) -> String {
    format!(
        "# {name}\n\nBuilt with [Zberg](https://github.com/atorline/zberg).\n\n```sh\ncargo run\n```\n"
    )
}

fn write(path: PathBuf, contents: &str) -> Result<(), String> {
    std::fs::write(&path, contents)
        .map_err(|error| format!("cannot write {}: {error}", path.display()))
}
