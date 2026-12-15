//! Headless harness for Zberg. Mounts a tree, lets tests query text and nodes,
//! and offers a counting allocator for leak checks. No window, no renderer.

use std::alloc::{GlobalAlloc, Layout};
use std::sync::atomic::{AtomicUsize, Ordering};

use zberg_core::scope::{Scope, create_scope, dispose_scope, with_scope};
use zberg_core::tree::{Element, children, node_kind, node_text};
use zberg_core::{Signal, signal};

/// Install with `#[global_allocator]` in the test binary that needs leak checks.
pub struct CountingAlloc;

static LIVE: AtomicUsize = AtomicUsize::new(0);
static ALLOCS: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        LIVE.fetch_add(layout.size(), Ordering::Relaxed);
        ALLOCS.fetch_add(1, Ordering::Relaxed);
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
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { std::alloc::System.realloc(ptr, layout, new_size) }
    }
}

pub fn live_bytes() -> usize {
    LIVE.load(Ordering::Relaxed)
}

pub fn alloc_count() -> usize {
    ALLOCS.load(Ordering::Relaxed)
}

/// A mounted tree plus its owning scope.
pub struct Mounted {
    pub root: Element,
    scope: Scope,
}

impl Mounted {
    pub fn texts(&self) -> Vec<String> {
        let mut out = Vec::new();
        self.walk(|node| {
            if let Some(text) = node_text(node) {
                out.push(text);
            }
        });
        out
    }

    pub fn find_text(&self, needle: &str) -> Option<Element> {
        let mut found = None;
        self.walk(|node| {
            if found.is_none()
                && let Some(text) = node_text(node)
                && text.contains(needle)
            {
                found = Some(node);
            }
        });
        found
    }

    pub fn node_count(&self) -> usize {
        let mut count = 0;
        self.walk(|_| count += 1);
        count
    }

    pub fn root_kind(&self) -> Option<zberg_core::NodeKind> {
        node_kind(self.root)
    }

    pub fn dispose(self) {
        dispose_scope(self.scope);
    }

    fn walk(&self, mut visit: impl FnMut(Element)) {
        let mut stack = vec![self.root];
        while let Some(node) = stack.pop() {
            visit(node);
            let mut kids = children(node);
            kids.reverse();
            stack.extend(kids);
        }
    }
}

/// Mount a view in a fresh scope.
pub fn mount(view: impl FnOnce() -> Element) -> Mounted {
    let scope = create_scope();
    let root = with_scope(scope, view);
    Mounted { root, scope }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zberg_core::{column, text};

    #[test]
    fn mount_and_find_text() {
        let app = mount(|| column().child(text("hello")).child(text("world")).build());
        assert_eq!(app.node_count(), 3);
        assert!(app.find_text("world").is_some());
        assert_eq!(app.texts(), vec!["hello".to_string(), "world".to_string()]);
        app.dispose();
    }
}

/// Rebuild-on-change harness: disposes the previous scope and rebuilds the view.
/// External state (signals created outside the view) survives rebuilds.
pub struct Harness {
    build: Box<dyn Fn() -> Element>,
    current: Option<(Scope, Element)>,
    rebuilds: usize,
}

impl Harness {
    pub fn new(build: impl Fn() -> Element + 'static) -> Self {
        let mut harness = Self {
            build: Box::new(build),
            current: None,
            rebuilds: 0,
        };
        harness.rebuild();
        harness
    }

    pub fn rebuild(&mut self) {
        if let Some((scope, _)) = self.current.take() {
            dispose_scope(scope);
        }
        let scope = create_scope();
        let root = with_scope(scope, || (self.build)());
        self.current = Some((scope, root));
        self.rebuilds += 1;
        let _ = zberg_core::take_dirty();
    }

    /// One application frame: rebuild only if a signal changed since the last
    /// frame. Returns true when a rebuild happened.
    pub fn frame(&mut self) -> bool {
        if zberg_core::take_dirty() {
            self.rebuild();
            true
        } else {
            false
        }
    }

    pub fn root(&self) -> Option<Element> {
        self.current.as_ref().map(|(_, root)| *root)
    }

    pub fn rebuilds(&self) -> usize {
        self.rebuilds
    }

    pub fn dispose(mut self) {
        if let Some((scope, _)) = self.current.take() {
            dispose_scope(scope);
        }
    }
}

/// Create an external signal that survives view rebuilds.
pub fn external_signal<T: 'static>(value: T) -> Signal<T> {
    signal(value)
}

#[cfg(test)]
mod rebuild_tests {
    use super::*;
    use zberg_core::diagnostics::stats;
    use zberg_core::{children, column, node_text, text};

    #[test]
    fn rebuild_swaps_view_and_disposes_previous_scope() {
        let open = external_signal(false);
        let flag = open.read_only();
        let build = move || {
            let label = if flag.get() { "overlay" } else { "main" };
            column().child(text(label)).build()
        };
        let mut harness = Harness::new(build);
        let root = harness.root().unwrap();
        assert_eq!(node_text(children(root)[0]).as_deref(), Some("main"));

        open.set(true);
        harness.rebuild();
        let root = harness.root().unwrap();
        assert_eq!(node_text(children(root)[0]).as_deref(), Some("overlay"));
        assert_eq!(harness.rebuilds(), 2);
        harness.dispose();
    }

    #[test]
    fn repeated_rebuilds_do_not_grow_live_nodes() {
        let build = || column().child(text("row")).build();
        let mut harness = Harness::new(build);
        for _ in 0..5 {
            harness.rebuild();
        }
        let baseline = stats().nodes;
        for _ in 0..200 {
            harness.rebuild();
        }
        assert_eq!(stats().nodes, baseline, "old scopes must be disposed");
        harness.dispose();
    }
}

#[cfg(test)]
mod frame_tests {
    use super::*;
    use zberg_core::{children, column, node_text, text};

    fn root_text(harness: &Harness) -> String {
        node_text(children(harness.root().unwrap())[0]).unwrap()
    }

    #[test]
    fn frame_rebuilds_only_after_signal_writes() {
        let count = external_signal(0u32);
        let read = count.read_only();
        let mut harness =
            Harness::new(move || column().child(text(format!("v{}", read.get()))).build());
        assert_eq!(root_text(&harness), "v0");
        assert!(!harness.frame(), "no write, no rebuild");

        count.set(1);
        assert!(harness.frame());
        assert_eq!(root_text(&harness), "v1");
        assert_eq!(harness.rebuilds(), 2);

        count.set(1);
        assert!(harness.frame());
        assert!(!harness.frame(), "flag cleared after rebuild");
    }
}
