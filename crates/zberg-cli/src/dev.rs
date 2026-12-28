//! `zberg dev`: watch source files, rebuild, and restart the app process.
//! This is not hot reload; state is lost on restart.

use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, UNIX_EPOCH};

const POLL: Duration = Duration::from_millis(350);

pub fn run(dir: &Path, once: bool) -> Result<(), String> {
    let manifest = dir.join("Cargo.toml");
    if !manifest.is_file() {
        return Err(format!(
            "{} has no Cargo.toml; run `zberg dev` inside a project",
            dir.display()
        ));
    }
    println!("[zberg dev] starting `cargo run` in {}", dir.display());
    let mut child = Some(spawn(dir)?);
    if once {
        return wait_once(child.take().expect("child"));
    }
    let mut stamp = fingerprint(dir);
    loop {
        std::thread::sleep(POLL);
        if let Some(running) = child.as_mut() {
            match running.try_wait() {
                Ok(Some(status)) => {
                    if !status.success() {
                        eprintln!("[zberg dev] process exited with {status}");
                    } else {
                        println!("[zberg dev] process exited; waiting for changes");
                    }
                    child = None;
                }
                Ok(None) => {}
                Err(error) => return Err(format!("cannot poll app process: {error}")),
            }
        }
        let next = fingerprint(dir);
        if next != stamp {
            stamp = next;
            println!("[zberg dev] change detected; restarting");
            if let Some(mut running) = child.take() {
                let _ = running.kill();
                let _ = running.wait();
            }
            child = Some(spawn(dir)?);
        }
    }
}

fn spawn(dir: &Path) -> Result<Child, String> {
    Command::new("cargo")
        .arg("run")
        .current_dir(dir)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|error| format!("cannot run cargo: {error}"))
}

fn wait_once(mut child: Child) -> Result<(), String> {
    let status = child
        .wait()
        .map_err(|error| format!("cannot wait for app: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("app exited with {status}"))
    }
}

/// Cheap source fingerprint: newest modification time plus total bytes across
/// `Cargo.toml`, `Cargo.lock`, and `src/`. `target/` and hidden dirs are skipped.
pub fn fingerprint(dir: &Path) -> (u128, u64) {
    let mut newest = 0u128;
    let mut bytes = 0u64;
    for file in ["Cargo.toml", "Cargo.lock"] {
        visit(&dir.join(file), &mut newest, &mut bytes);
    }
    walk(&dir.join("src"), &mut newest, &mut bytes);
    (newest, bytes)
}

fn walk(dir: &Path, newest: &mut u128, bytes: &mut u64) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with('.') || name == "target" {
            continue;
        }
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() {
            walk(&path, newest, bytes);
        } else {
            visit(&path, newest, bytes);
        }
    }
}

fn visit(path: &Path, newest: &mut u128, bytes: &mut u64) {
    let Ok(metadata) = std::fs::metadata(path) else {
        return;
    };
    if !metadata.is_file() {
        return;
    }
    *bytes = bytes.saturating_add(metadata.len());
    if let Ok(modified) = metadata.modified()
        && let Ok(duration) = modified.duration_since(UNIX_EPOCH)
    {
        let stamp = duration.as_nanos();
        if stamp > *newest {
            *newest = stamp;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fingerprint_changes_when_source_changes() {
        let dir = std::env::temp_dir().join(format!("zberg-dev-fp-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).expect("src dir");
        std::fs::write(dir.join("Cargo.toml"), "[package]\nname = \"x\"\n").unwrap();
        std::fs::write(dir.join("src/main.rs"), "fn main() {}\n").unwrap();
        let first = fingerprint(&dir);
        std::thread::sleep(Duration::from_millis(5));
        std::fs::write(dir.join("src/main.rs"), "fn main() { println!(\"hi\"); }\n").unwrap();
        let second = fingerprint(&dir);
        assert_ne!(
            first, second,
            "editing a source file must change the fingerprint"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
