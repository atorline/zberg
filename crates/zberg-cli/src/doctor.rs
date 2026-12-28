//! `zberg doctor`: environment and capability report.

use std::path::PathBuf;

pub fn print_report() {
    print!("{}", report());
}

/// Deterministic text report. Tests assert on the section keys.
pub fn report() -> String {
    let mut out = String::new();
    out.push_str("zberg doctor\n");
    out.push_str(&format!("zberg        {}\n", env!("CARGO_PKG_VERSION")));
    out.push_str(&format!(
        "os           {} ({})\n",
        std::env::consts::OS,
        std::env::consts::ARCH
    ));
    out.push_str(&format!("windowing    {}\n", windowing_backend()));
    out.push_str("renderer     cpu: tiny-skia + cosmic-text via softbuffer (dev renderer)\n");
    out.push_str("gpu          not available yet (opt-in GPU backend planned in M7b)\n");
    out.push_str(&format!("fonts        {}\n", fonts_report()));
    out.push_str("input        pointer, keyboard, Tab/Shift+Tab focus, text editing, selection\n");
    out.push_str("             missing: IME, clipboard, scroll wheel, pointer hover states\n");
    out.push_str(
        "a11y         roles/names/states in core (`a11y_tree` snapshots); platform bridge\n",
    );
    out.push_str("             (accesskit) and live-region announcements pending M7b\n");
    out.push_str("hot reload   not yet; `zberg dev` watches files and restarts the process\n");
    out.push_str(
        "state        hover/active/focus-visible variants resolve only when renderer states\n",
    );
    out.push_str("             are supplied; per-node state resolution pending M7b\n");
    out.push_str(
        "limits       CPU renderer and minimal shell (M7a); no GPU, no IME, no clipboard\n",
    );
    out
}

fn windowing_backend() -> &'static str {
    if cfg!(target_os = "macos") {
        "macos (winit 0.30)"
    } else if cfg!(target_os = "windows") {
        "win32 (winit 0.30)"
    } else if cfg!(target_os = "linux") {
        "x11 or wayland (winit 0.30)"
    } else {
        "unsupported platform"
    }
}

fn fonts_report() -> String {
    let dirs = system_font_dirs();
    let found: Vec<String> = dirs
        .iter()
        .filter(|dir| dir.is_dir())
        .map(|dir| dir.display().to_string())
        .collect();
    if found.is_empty() {
        "embedded Inter for the dev renderer; no system font directories found".to_string()
    } else {
        format!(
            "embedded Inter for the dev renderer; system font dirs: {}",
            found.join(", ")
        )
    }
}

fn system_font_dirs() -> Vec<PathBuf> {
    if cfg!(target_os = "macos") {
        let mut dirs = vec![
            PathBuf::from("/System/Library/Fonts"),
            PathBuf::from("/Library/Fonts"),
        ];
        if let Some(home) = std::env::var_os("HOME") {
            dirs.push(PathBuf::from(home).join("Library/Fonts"));
        }
        dirs
    } else if cfg!(target_os = "windows") {
        vec![PathBuf::from(r"C:\Windows\Fonts")]
    } else {
        let mut dirs = vec![
            PathBuf::from("/usr/share/fonts"),
            PathBuf::from("/usr/local/share/fonts"),
        ];
        if let Some(home) = std::env::var_os("HOME") {
            dirs.push(PathBuf::from(&home).join(".fonts"));
            dirs.push(PathBuf::from(&home).join(".local/share/fonts"));
        }
        dirs
    }
}
