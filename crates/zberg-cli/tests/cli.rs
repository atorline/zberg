//! CLI integration tests. They run the compiled `zberg` binary.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static COUNTER: AtomicU32 = AtomicU32::new(0);

fn zberg() -> Command {
    Command::new(env!("CARGO_BIN_EXE_zberg"))
}

fn temp_dir(label: &str) -> PathBuf {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "zberg-cli-test-{}-{}-{id}",
        std::process::id(),
        label
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir
}

fn facade_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../zberg")
        .canonicalize()
        .expect("facade path")
}

#[test]
fn version_and_help() {
    let output = zberg().arg("--version").output().expect("run");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.starts_with(&format!("zberg {}", env!("CARGO_PKG_VERSION"))),
        "got {stdout:?}"
    );

    let output = zberg().arg("help").output().expect("run");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("new <path>"));
    assert!(stdout.contains("dev [dir]"));
    assert!(stdout.contains("doctor"));
}

#[test]
fn unknown_command_fails_with_usage_hint() {
    let output = zberg().arg("frobnicate").output().expect("run");
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("unknown command `frobnicate`"));
}

#[test]
fn doctor_reports_platform_and_limits() {
    let output = zberg().arg("doctor").output().expect("run");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("zberg doctor"));
    assert!(stdout.contains(&format!("os           {}", std::env::consts::OS)));
    assert!(stdout.contains("windowing"));
    assert!(stdout.contains("renderer     cpu"));
    assert!(stdout.contains("a11y"));
    assert!(stdout.contains("accesskit"));
    assert!(stdout.contains("fonts"));
}

#[test]
fn new_scaffolds_a_buildable_project() {
    let parent = temp_dir("new");
    let project = parent.join("my-app");
    let output = zberg()
        .args(["new", project.to_str().unwrap(), "--name", "my-app"])
        .output()
        .expect("run");
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    for file in ["Cargo.toml", "src/main.rs", "README.md", ".gitignore"] {
        assert!(project.join(file).is_file(), "missing {file}");
    }
    let manifest = std::fs::read_to_string(project.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("name = \"my-app\""));
    assert!(manifest.contains("zberg = \"0.2\""));
    let main = std::fs::read_to_string(project.join("src/main.rs")).unwrap();
    assert!(main.contains("use zberg::prelude::*;"));
    assert!(main.contains("zberg::run_with("));
    assert!(main.contains("Button::new"));
    assert!(main.contains(".title(\"my-app\")"));

    // Refuses to overwrite a non-empty directory.
    let output = zberg()
        .args(["new", project.to_str().unwrap()])
        .output()
        .expect("run");
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("not empty"));

    // Invalid crate names are rejected before touching the disk.
    let bad = parent.join("bad");
    let output = zberg()
        .args(["new", bad.to_str().unwrap(), "--name", "1nope"])
        .output()
        .expect("run");
    assert_eq!(output.status.code(), Some(2));
    assert!(!bad.exists());

    let _ = std::fs::remove_dir_all(parent);
}

#[test]
fn new_with_local_zberg_path_writes_path_dependency() {
    let parent = temp_dir("path");
    let project = parent.join("local-app");
    let facade = facade_path();
    let output = zberg()
        .args([
            "new",
            project.to_str().unwrap(),
            "--zberg-path",
            facade.to_str().unwrap(),
        ])
        .output()
        .expect("run");
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let manifest = std::fs::read_to_string(project.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("zberg = { path = "));
    assert!(manifest.contains("zberg"));
    let _ = std::fs::remove_dir_all(parent);
}

#[test]
fn dev_requires_a_cargo_project() {
    let dir = temp_dir("dev");
    let output = zberg()
        .args(["dev", dir.to_str().unwrap()])
        .output()
        .expect("run");
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("no Cargo.toml"));
    let _ = std::fs::remove_dir_all(dir);
}

/// Full E2E: `zberg new` then `cargo check` the generated app against the local
/// facade. Ignored by default because it compiles a fresh crate.
#[test]
#[ignore = "compiles a generated project; run with --ignored"]
fn e2e_new_then_cargo_check() {
    let parent = temp_dir("e2e");
    let project = parent.join("e2e-app");
    let facade = facade_path();
    let output = zberg()
        .args([
            "new",
            project.to_str().unwrap(),
            "--name",
            "e2e-app",
            "--zberg-path",
            facade.to_str().unwrap(),
        ])
        .output()
        .expect("run");
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let target = facade.join("../../target/cli-e2e");
    let status = Command::new("cargo")
        .arg("check")
        .current_dir(&project)
        .env("CARGO_TARGET_DIR", target)
        .status()
        .expect("cargo check");
    assert!(status.success(), "generated project failed to build");
    let _ = std::fs::remove_dir_all(parent);
}
