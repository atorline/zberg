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

/// Byte sizes of core structures, checked by `cargo xtask budget` against the
/// per-structure ceilings in `budget.toml`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SizeReport {
    /// Retained node record.
    pub node_record: usize,
    /// Reactive signal slot.
    pub signal_slot: usize,
    /// Resolved visual style attached to a node.
    pub resolved_style: usize,
    /// Layout style attached to a node.
    pub layout_style: usize,
    /// Computed layout rectangle.
    pub layout_rect: usize,
}

/// Measure structural sizes with `size_of`.
pub fn size_report() -> SizeReport {
    SizeReport {
        node_record: crate::tree::NODE_RECORD_SIZE,
        signal_slot: crate::reactive::runtime::signal_slot_size(),
        resolved_style: std::mem::size_of::<zberg_style::ResolvedStyle>(),
        layout_style: std::mem::size_of::<zberg_layout::LayoutStyle>(),
        layout_rect: std::mem::size_of::<zberg_layout::LayoutRect>(),
    }
}
