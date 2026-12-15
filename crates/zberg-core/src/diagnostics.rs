//! Internal counters for tests and devtools. Not a stability guarantee.

/// Live counts for each arena. Useful for leak checks and diagnostics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stats {
    pub signals: usize,
    pub memos: usize,
    pub effects: usize,
    pub nodes: usize,
}

pub fn stats() -> Stats {
    crate::reactive::runtime::with_rt(|rt| rt.stats())
}

/// Returns true if any signal was written since the last call, clearing the flag.
/// The app loop uses this to decide whether to rebuild the view once per frame.
pub fn take_dirty() -> bool {
    crate::reactive::runtime::take_dirty()
}
