//! `zberg` command-line tool (alpha): `new`, `dev`, `doctor`.
//!
//! The CLI is a standalone binary with no dependencies. It never links the UI
//! crates; `doctor` reports what the current Zberg release supports.

mod dev;
mod doctor;
mod scaffold;

use std::process::ExitCode;

const HELP: &str = "\
zberg — native Rust UI toolkit CLI (alpha)

USAGE:
    zberg <COMMAND>

COMMANDS:
    new <path> [--name <crate>] [--zberg-path <dir>]   Create a new project
    dev [dir] [--once]                                Rebuild and restart on changes
    doctor                                            Report platform, backend, and limits
    help                                              Show this help
    version                                           Show the version

OPTIONS:
    -h, --help       Show help
    -V, --version    Show version

`new` writes a dependency on `zberg = \"0.2\"`. Pass `--zberg-path` to point at
a local facade checkout (`crates/zberg`) while developing Zberg itself.
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &[String]) -> Result<(), String> {
    let Some(command) = args.first().map(String::as_str) else {
        print!("{HELP}");
        return Err("missing command".into());
    };
    match command {
        "help" | "--help" | "-h" => {
            print!("{HELP}");
            Ok(())
        }
        "version" | "--version" | "-V" => {
            println!("zberg {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        "new" => new_command(&args[1..]),
        "dev" => dev_command(&args[1..]),
        "doctor" => {
            doctor::print_report();
            Ok(())
        }
        other => Err(format!("unknown command `{other}`; run `zberg help`")),
    }
}

fn new_command(args: &[String]) -> Result<(), String> {
    let mut path: Option<String> = None;
    let mut name: Option<String> = None;
    let mut zberg_path: Option<String> = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--name" => {
                index += 1;
                name = Some(args.get(index).ok_or("--name requires a value")?.clone());
            }
            "--zberg-path" => {
                index += 1;
                zberg_path = Some(
                    args.get(index)
                        .ok_or("--zberg-path requires a directory")?
                        .clone(),
                );
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown option `{other}` for `new`"));
            }
            other => {
                if path.is_some() {
                    return Err("`new` takes a single path".into());
                }
                path = Some(other.to_string());
            }
        }
        index += 1;
    }
    let path = path.ok_or("usage: zberg new <path> [--name <crate>] [--zberg-path <dir>]")?;
    let options = scaffold::NewOptions {
        path: std::path::PathBuf::from(&path),
        name,
        zberg_path: zberg_path.map(std::path::PathBuf::from),
    };
    let created = scaffold::create_project(&options)?;
    println!("Created `{}` at {}", created.name, created.root.display());
    println!("Next steps:");
    println!("  cd {}", path);
    println!("  cargo run      # builds and opens the window");
    println!("  zberg dev      # rebuilds and restarts on file changes");
    Ok(())
}

fn dev_command(args: &[String]) -> Result<(), String> {
    let mut dir = ".".to_string();
    let mut once = false;
    for arg in args {
        match arg.as_str() {
            "--once" => once = true,
            other if other.starts_with('-') => {
                return Err(format!("unknown option `{other}` for `dev`"));
            }
            other => dir = other.to_string(),
        }
    }
    dev::run(&std::path::PathBuf::from(dir), once)
}
