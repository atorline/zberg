//! Workspace maintenance tasks.
//!
//! `cargo xtask budget` measures the headless `hello` scene and core structure
//! sizes and compares them against `budget.toml` at the repository root.
//! `cargo xtask budget --write` rewrites `budget.toml` from the measurements
//! (ratchet: ceilings may only go down; review the diff before committing).

use std::path::PathBuf;
use std::time::Instant;

use zberg_core::{
    LayoutStyle, Size, column, compute_layout, create_scope, diagnostics, dispose_scope, signal,
    text, with_scope,
};
use zberg_kit::Button;
use zberg_render::text_engine;

#[global_allocator]
static ALLOC: zberg_test::CountingAlloc = zberg_test::CountingAlloc;

const WARMUP_FRAMES: usize = 30;
const MEASURED_FRAMES: usize = 120;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("budget") => {
            let write = args.iter().any(|arg| arg == "--write");
            if let Err(error) = budget(write) {
                eprintln!("budget: {error}");
                std::process::exit(1);
            }
        }
        _ => {
            eprintln!("usage: cargo xtask budget [--write]");
            std::process::exit(2);
        }
    }
}

fn budget_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("budget.toml")
}

struct Measurements {
    node_record: usize,
    signal_slot: usize,
    resolved_style: usize,
    layout_style_bytes: usize,
    layout_rect_bytes: usize,
    live_heap_bytes: usize,
    leak_bytes: usize,
    alloc_per_frame: usize,
    frame_p50_us: u128,
    frame_p99_us: u128,
}

fn hello_root() -> zberg_core::Element {
    let clicks = signal(0u32);
    column()
        .style(LayoutStyle::new().size(800.0, 600.0))
        .class("bg-surface p-8 gap-4")
        .child(text(format!("Clicked {} times", clicks.get())))
        .child(
            Button::new("Click me")
                .on_click(move || clicks.update(|value| *value += 1))
                .view(),
        )
        .build()
}

fn frame(engine: &mut zberg_core::TextEngine) -> usize {
    let scope = create_scope();
    with_scope(scope, || {
        let root = hello_root();
        compute_layout(root, Size::new(800.0, 600.0), engine).expect("hello layout");
    });
    dispose_scope(scope);
    zberg_test::alloc_count()
}

fn measure() -> Measurements {
    let sizes = diagnostics::size_report();
    let mut engine = text_engine();

    // Warm up font shaping and allocator caches before any measurement.
    for _ in 0..WARMUP_FRAMES {
        frame(&mut engine);
    }

    // Live heap held by one built and laid-out hello frame, and the leak after
    // disposing its scope.
    let scope = create_scope();
    let before_live = zberg_test::live_bytes();
    with_scope(scope, || {
        let root = hello_root();
        compute_layout(root, Size::new(800.0, 600.0), &mut engine).expect("hello layout");
    });
    let live_heap_bytes = zberg_test::live_bytes().saturating_sub(before_live);
    dispose_scope(scope);
    let after_live = zberg_test::live_bytes();
    let leak_bytes = after_live.saturating_sub(before_live);

    // Steady-state allocations and frame time: full rebuild + layout per frame.
    let alloc_before = zberg_test::alloc_count();
    let mut samples = Vec::with_capacity(MEASURED_FRAMES);
    for _ in 0..MEASURED_FRAMES {
        let start = Instant::now();
        frame(&mut engine);
        samples.push(start.elapsed());
    }
    let alloc_after = zberg_test::alloc_count();
    let alloc_per_frame = (alloc_after - alloc_before).div_ceil(MEASURED_FRAMES);
    samples.sort();
    let p50 = samples[samples.len() / 2];
    let p99 = samples[samples.len() * 99 / 100];

    Measurements {
        node_record: sizes.node_record,
        signal_slot: sizes.signal_slot,
        resolved_style: sizes.resolved_style,
        layout_style_bytes: sizes.layout_style,
        layout_rect_bytes: sizes.layout_rect,
        live_heap_bytes,
        leak_bytes,
        alloc_per_frame,
        frame_p50_us: p50.as_micros(),
        frame_p99_us: p99.as_micros(),
    }
}

fn render_budget(measured: &Measurements, header: &str) -> String {
    format!(
        "{header}\n\
         \n[structure] # bytes, size_of\n\
         node_record_bytes = {}\n\
         signal_slot_bytes = {}\n\
         resolved_style_bytes = {}\n\
         layout_style_bytes = {}\n\
         layout_rect_bytes = {}\n\
         \n[hello] # 800x600, text + Button, headless rebuild + layout per frame\n\
         live_heap_bytes = {}\n\
         leak_bytes = {}\n\
         alloc_per_frame = {}\n",
        measured.node_record,
        measured.signal_slot,
        measured.resolved_style,
        measured.layout_style_bytes,
        measured.layout_rect_bytes,
        measured.live_heap_bytes,
        measured.leak_bytes,
        measured.alloc_per_frame,
    )
}

fn budget(write: bool) -> Result<(), String> {
    let measured = measure();
    let path = budget_path();
    let header = "# Generated by `cargo xtask budget --write`; ceilings only go down.\n\
                  # Scene: hello 800x600 (text + Button), headless rebuild + layout per frame.";
    if write {
        std::fs::write(&path, render_budget(&measured, header))
            .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
        println!("wrote {}", path.display());
        return Ok(());
    }
    let text = std::fs::read_to_string(&path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let limit = |key: &str| -> Result<u64, String> {
        text.lines()
            .find_map(|line| {
                let line = line.split('#').next().unwrap_or("").trim();
                let (name, value) = line.split_once('=')?;
                (name.trim() == key)
                    .then(|| value.trim().parse::<u64>().ok())
                    .flatten()
            })
            .ok_or_else(|| format!("budget.toml is missing `{key}`"))
    };
    let checks: Vec<(&str, u64, u64)> = vec![
        (
            "node_record_bytes",
            measured.node_record as u64,
            limit("node_record_bytes")?,
        ),
        (
            "signal_slot_bytes",
            measured.signal_slot as u64,
            limit("signal_slot_bytes")?,
        ),
        (
            "resolved_style_bytes",
            measured.resolved_style as u64,
            limit("resolved_style_bytes")?,
        ),
        (
            "layout_style_bytes",
            measured.layout_style_bytes as u64,
            limit("layout_style_bytes")?,
        ),
        (
            "layout_rect_bytes",
            measured.layout_rect_bytes as u64,
            limit("layout_rect_bytes")?,
        ),
        (
            "live_heap_bytes",
            measured.live_heap_bytes as u64,
            limit("live_heap_bytes")?,
        ),
        (
            "leak_bytes",
            measured.leak_bytes as u64,
            limit("leak_bytes")?,
        ),
        (
            "alloc_per_frame",
            measured.alloc_per_frame as u64,
            limit("alloc_per_frame")?,
        ),
    ];
    let mut failed = 0;
    println!(
        "{:<24} {:>12} {:>12}  status",
        "metric", "measured", "ceiling"
    );
    for (name, value, ceiling) in &checks {
        let ok = value <= ceiling;
        if !ok {
            failed += 1;
        }
        println!(
            "{name:<24} {value:>12} {ceiling:>12}  {}",
            if ok { "ok" } else { "OVER" }
        );
    }
    println!(
        "\nhello frame (rebuild + layout, headless): p50 {:.3} ms, p99 {:.3} ms",
        measured.frame_p50_us as f64 / 1000.0,
        measured.frame_p99_us as f64 / 1000.0
    );
    if failed > 0 {
        return Err(format!("{failed} budget ceiling(s) exceeded"));
    }
    Ok(())
}
