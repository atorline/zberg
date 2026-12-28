//! Bridge between the retained tree and the layout engine.
//!
//! The layout tree is rebuilt on every call. M2 does not do incremental sync;
//! that is a later optimization once the API is stable.

use crate::NodeKind;
use crate::text::{TextEngine, TextStyle};
use crate::tree::{
    Element, children, clear_layouts, layout_style, node_kind, node_text, set_layout, text_style,
};
use zberg_layout::{LayoutError, LayoutId, LayoutTree, Size};

thread_local! {
    static VIEWPORT: std::cell::Cell<(f32, f32)> = const { std::cell::Cell::new((0.0, 0.0)) };
}

/// Size passed to the most recent [`compute_layout`] call. Popup placement
/// (flip and shift inside the viewport) reads this when a control opens.
pub fn viewport() -> Size<f32> {
    VIEWPORT.with(|cell| {
        let (width, height) = cell.get();
        Size::new(width, height)
    })
}

/// Lay out `root` inside `available` space and store rectangles on the nodes.
///
/// Rectangles are relative to the parent. Read them with
/// [`crate::tree::node_layout`].
pub fn compute_layout(
    root: Element,
    available: Size<f32>,
    engine: &mut TextEngine,
) -> Result<(), LayoutError> {
    let mut tree = LayoutTree::new();
    let mut texts: Vec<Option<(String, TextStyle)>> = Vec::new();
    let mut elements: Vec<(Element, LayoutId)> = Vec::new();

    let root_id = build(root, &mut tree, &mut texts, &mut elements);

    VIEWPORT.with(|cell| cell.set((available.width, available.height)));
    clear_layouts();
    tree.compute(root_id, available, |id, known, space| {
        match texts
            .get(id.raw() as usize)
            .and_then(|entry| entry.as_ref())
        {
            Some((text, style)) => engine.measure(text, *style, known, space),
            None => Size::ZERO,
        }
    })?;

    for (element, id) in elements {
        if let Some(rect) = tree.layout(id) {
            set_layout(element, rect);
        }
    }
    Ok(())
}

fn build(
    element: Element,
    tree: &mut LayoutTree,
    texts: &mut Vec<Option<(String, TextStyle)>>,
    elements: &mut Vec<(Element, LayoutId)>,
) -> LayoutId {
    let style = layout_style(element);
    let kids = children(element);

    let id = if kids.is_empty() {
        match node_kind(element) {
            Some(NodeKind::Text) => {
                let id = tree.add_leaf_measured(style);
                let index = id.raw() as usize;
                if texts.len() <= index {
                    texts.resize(index + 1, None);
                }
                let content = node_text(element).unwrap_or_default();
                texts[index] = Some((content, text_style(element)));
                id
            }
            _ => tree.add_leaf(style),
        }
    } else {
        let child_ids: Vec<LayoutId> = kids
            .into_iter()
            .map(|child| build(child, tree, texts, elements))
            .collect();
        tree.add_node(style, &child_ids)
    };

    elements.push((element, id));
    id
}
