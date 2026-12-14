//! Steady-state leak check. Uses its own counting allocator so the core crate
//! does not depend on the (unpublished) zberg-test harness.

use std::alloc::{GlobalAlloc, Layout};
use std::sync::atomic::{AtomicUsize, Ordering};

use zberg_core::{create_scope, dispose_scope, view, with_scope};

struct CountingAlloc;

static LIVE: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        LIVE.fetch_add(layout.size(), Ordering::Relaxed);
        unsafe { std::alloc::System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
        unsafe { std::alloc::System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if new_size >= layout.size() {
            LIVE.fetch_add(new_size - layout.size(), Ordering::Relaxed);
        } else {
            LIVE.fetch_sub(layout.size() - new_size, Ordering::Relaxed);
        }
        unsafe { std::alloc::System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOC: CountingAlloc = CountingAlloc;

fn live_bytes() -> usize {
    LIVE.load(Ordering::Relaxed)
}

#[test]
fn repeated_mount_dispose_is_steady() {
    let build = || {
        view! {
            <column>
                <text>{"hello"}</text>
                <column>
                    <text>{"nested"}</text>
                </column>
            </column>
        }
    };

    for _ in 0..10 {
        let scope = create_scope();
        with_scope(scope, build);
        dispose_scope(scope);
    }

    let baseline = live_bytes();

    for _ in 0..1000 {
        let scope = create_scope();
        with_scope(scope, build);
        dispose_scope(scope);
    }

    let after = live_bytes();
    let growth = after.saturating_sub(baseline);
    assert!(
        growth <= 64 * 1024,
        "live heap grew by {growth} bytes over 1000 mount/dispose cycles"
    );
}
