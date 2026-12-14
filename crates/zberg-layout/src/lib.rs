//! Flex layout for Zberg, backed by taffy.
//!
//! Taffy never appears in this crate's public API. The wrapper exists so the
//! backend can be replaced without touching user code.

use std::fmt;

use taffy::compute_leaf_layout;
use taffy::prelude::*;

/// Handle to a node inside [`LayoutTree`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LayoutId(u32);

impl LayoutId {
    fn index(self) -> usize {
        self.0 as usize
    }

    /// Raw index. Used by measurement callbacks that keep side tables.
    pub fn raw(self) -> u32 {
        self.0
    }
}

/// Two-dimensional size.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Size<T> {
    pub width: T,
    pub height: T,
}

impl<T> Size<T> {
    pub const fn new(width: T, height: T) -> Self {
        Self { width, height }
    }
}

impl Size<f32> {
    pub const ZERO: Self = Self::new(0.0, 0.0);
}

/// Rect produced by layout, relative to the parent.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LayoutRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Sizing constraint handed to a measure function.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AvailableSpace {
    Definite(f32),
    MinContent,
    MaxContent,
}

/// Dimensions already fixed by the layout algorithm.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KnownSize {
    pub width: Option<f32>,
    pub height: Option<f32>,
    /// Width of the parent's content box, when the layout engine knows it.
    pub parent_width: Option<f32>,
}

/// Auto, fixed length, or percentage for a box dimension.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Dimension {
    #[default]
    Auto,
    Length(f32),
    Percent(f32),
}

impl Dimension {
    pub const fn length(value: f32) -> Self {
        Self::Length(value)
    }

    /// Percentage in CSS points: `50.0` means 50%.
    pub const fn percent(value: f32) -> Self {
        Self::Percent(value)
    }

    pub const fn auto() -> Self {
        Self::Auto
    }
}

impl From<f32> for Dimension {
    fn from(value: f32) -> Self {
        Self::Length(value)
    }
}

/// Four-sided spacing in pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EdgeInsets {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl EdgeInsets {
    pub const ZERO: Self = Self {
        top: 0.0,
        right: 0.0,
        bottom: 0.0,
        left: 0.0,
    };

    pub const fn all(value: f32) -> Self {
        Self {
            top: value,
            right: value,
            bottom: value,
            left: value,
        }
    }

    pub const fn xy(x: f32, y: f32) -> Self {
        Self {
            top: y,
            right: x,
            bottom: y,
            left: x,
        }
    }

    pub const fn new(top: f32, right: f32, bottom: f32, left: f32) -> Self {
        Self {
            top,
            right,
            bottom,
            left,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Display {
    #[default]
    Flex,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FlexDirection {
    #[default]
    Row,
    Column,
    RowReverse,
    ColumnReverse,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FlexWrap {
    #[default]
    NoWrap,
    Wrap,
    WrapReverse,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Justify {
    #[default]
    Start,
    Center,
    End,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Align {
    Start,
    Center,
    End,
    #[default]
    Stretch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AlignContent {
    Start,
    Center,
    End,
    #[default]
    Stretch,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Position {
    #[default]
    Relative,
    Absolute,
}

/// Layout properties for one node. Taffy types stay behind this struct.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayoutStyle {
    pub display: Display,
    pub direction: FlexDirection,
    pub wrap: FlexWrap,
    pub justify: Justify,
    pub align_items: Align,
    pub align_self: Option<Align>,
    pub align_content: AlignContent,
    pub gap: f32,
    pub padding: EdgeInsets,
    pub margin: EdgeInsets,
    pub width: Dimension,
    pub height: Dimension,
    pub min_width: Dimension,
    pub min_height: Dimension,
    pub max_width: Dimension,
    pub max_height: Dimension,
    pub flex_grow: f32,
    pub flex_shrink: f32,
    pub flex_basis: Dimension,
    pub position: Position,
    pub inset: EdgeInsets,
    pub aspect_ratio: Option<f32>,
}

impl Default for LayoutStyle {
    fn default() -> Self {
        Self {
            display: Display::Flex,
            direction: FlexDirection::Row,
            wrap: FlexWrap::NoWrap,
            justify: Justify::Start,
            align_items: Align::Stretch,
            align_self: None,
            align_content: AlignContent::Stretch,
            gap: 0.0,
            padding: EdgeInsets::ZERO,
            margin: EdgeInsets::ZERO,
            width: Dimension::Auto,
            height: Dimension::Auto,
            min_width: Dimension::Auto,
            min_height: Dimension::Auto,
            max_width: Dimension::Auto,
            max_height: Dimension::Auto,
            flex_grow: 0.0,
            flex_shrink: 1.0,
            flex_basis: Dimension::Auto,
            position: Position::Relative,
            inset: EdgeInsets::ZERO,
            aspect_ratio: None,
        }
    }
}

impl LayoutStyle {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn display(mut self, value: Display) -> Self {
        self.display = value;
        self
    }

    pub fn direction(mut self, value: FlexDirection) -> Self {
        self.direction = value;
        self
    }

    pub fn wrap(mut self, value: FlexWrap) -> Self {
        self.wrap = value;
        self
    }

    pub fn justify(mut self, value: Justify) -> Self {
        self.justify = value;
        self
    }

    pub fn align_items(mut self, value: Align) -> Self {
        self.align_items = value;
        self
    }

    pub fn align_self(mut self, value: Align) -> Self {
        self.align_self = Some(value);
        self
    }

    pub fn align_content(mut self, value: AlignContent) -> Self {
        self.align_content = value;
        self
    }

    pub fn gap(mut self, value: f32) -> Self {
        self.gap = value;
        self
    }

    pub fn padding(mut self, value: EdgeInsets) -> Self {
        self.padding = value;
        self
    }

    pub fn margin(mut self, value: EdgeInsets) -> Self {
        self.margin = value;
        self
    }

    pub fn width(mut self, value: impl Into<Dimension>) -> Self {
        self.width = value.into();
        self
    }

    pub fn height(mut self, value: impl Into<Dimension>) -> Self {
        self.height = value.into();
        self
    }

    pub fn size(mut self, width: impl Into<Dimension>, height: impl Into<Dimension>) -> Self {
        self.width = width.into();
        self.height = height.into();
        self
    }

    pub fn min_width(mut self, value: impl Into<Dimension>) -> Self {
        self.min_width = value.into();
        self
    }

    pub fn min_height(mut self, value: impl Into<Dimension>) -> Self {
        self.min_height = value.into();
        self
    }

    pub fn max_width(mut self, value: impl Into<Dimension>) -> Self {
        self.max_width = value.into();
        self
    }

    pub fn max_height(mut self, value: impl Into<Dimension>) -> Self {
        self.max_height = value.into();
        self
    }

    pub fn flex_grow(mut self, value: f32) -> Self {
        self.flex_grow = value;
        self
    }

    pub fn flex_shrink(mut self, value: f32) -> Self {
        self.flex_shrink = value;
        self
    }

    pub fn flex_basis(mut self, value: impl Into<Dimension>) -> Self {
        self.flex_basis = value.into();
        self
    }

    pub fn position(mut self, value: Position) -> Self {
        self.position = value;
        self
    }

    pub fn inset(mut self, value: EdgeInsets) -> Self {
        self.inset = value;
        self
    }

    pub fn aspect_ratio(mut self, value: f32) -> Self {
        self.aspect_ratio = Some(value);
        self
    }
}

impl From<LayoutStyle> for taffy::Style {
    fn from(value: LayoutStyle) -> Self {
        taffy::Style {
            display: match value.display {
                Display::Flex => taffy::Display::Flex,
                Display::None => taffy::Display::None,
            },
            flex_direction: match value.direction {
                FlexDirection::Row => taffy::FlexDirection::Row,
                FlexDirection::Column => taffy::FlexDirection::Column,
                FlexDirection::RowReverse => taffy::FlexDirection::RowReverse,
                FlexDirection::ColumnReverse => taffy::FlexDirection::ColumnReverse,
            },
            flex_wrap: match value.wrap {
                FlexWrap::NoWrap => taffy::FlexWrap::NoWrap,
                FlexWrap::Wrap => taffy::FlexWrap::Wrap,
                FlexWrap::WrapReverse => taffy::FlexWrap::WrapReverse,
            },
            justify_content: match value.justify {
                Justify::Start => taffy::JustifyContent::FLEX_START,
                Justify::Center => taffy::JustifyContent::CENTER,
                Justify::End => taffy::JustifyContent::FLEX_END,
                Justify::SpaceBetween => taffy::JustifyContent::SPACE_BETWEEN,
                Justify::SpaceAround => taffy::JustifyContent::SPACE_AROUND,
                Justify::SpaceEvenly => taffy::JustifyContent::SPACE_EVENLY,
            },
            align_items: align(value.align_items),
            align_self: value.align_self.map(align_self),
            align_content: match value.align_content {
                AlignContent::Start => taffy::AlignContent::START,
                AlignContent::Center => taffy::AlignContent::CENTER,
                AlignContent::End => taffy::AlignContent::END,
                AlignContent::Stretch => taffy::AlignContent::STRETCH,
                AlignContent::SpaceBetween => taffy::AlignContent::SPACE_BETWEEN,
                AlignContent::SpaceAround => taffy::AlignContent::SPACE_AROUND,
                AlignContent::SpaceEvenly => taffy::AlignContent::SPACE_EVENLY,
            },
            gap: taffy::Size {
                width: LengthPercentage::length(value.gap),
                height: LengthPercentage::length(value.gap),
            },
            padding: rect_lp(value.padding),
            margin: rect_lpa(value.margin),
            size: taffy::Size {
                width: value.width.into(),
                height: value.height.into(),
            },
            min_size: taffy::Size {
                width: value.min_width.into(),
                height: value.min_height.into(),
            },
            max_size: taffy::Size {
                width: value.max_width.into(),
                height: value.max_height.into(),
            },
            flex_grow: value.flex_grow,
            flex_shrink: value.flex_shrink,
            flex_basis: value.flex_basis.into(),
            position: match value.position {
                Position::Relative => taffy::Position::Relative,
                Position::Absolute => taffy::Position::Absolute,
            },
            inset: taffy::Rect {
                left: LengthPercentageAuto::length(value.inset.left),
                right: LengthPercentageAuto::length(value.inset.right),
                top: LengthPercentageAuto::length(value.inset.top),
                bottom: LengthPercentageAuto::length(value.inset.bottom),
            },
            aspect_ratio: value.aspect_ratio,
            ..Default::default()
        }
    }
}

impl From<Dimension> for taffy::Dimension {
    fn from(value: Dimension) -> Self {
        match value {
            Dimension::Auto => taffy::Dimension::auto(),
            Dimension::Length(v) => taffy::Dimension::length(v),
            Dimension::Percent(v) => taffy::Dimension::percent(v / 100.0),
        }
    }
}

impl From<Dimension> for taffy::LengthPercentageAuto {
    fn from(value: Dimension) -> Self {
        match value {
            Dimension::Auto => taffy::LengthPercentageAuto::auto(),
            Dimension::Length(v) => taffy::LengthPercentageAuto::length(v),
            Dimension::Percent(v) => taffy::LengthPercentageAuto::percent(v / 100.0),
        }
    }
}

fn align(value: Align) -> taffy::AlignItems {
    match value {
        Align::Start => taffy::AlignItems::FLEX_START,
        Align::Center => taffy::AlignItems::CENTER,
        Align::End => taffy::AlignItems::FLEX_END,
        Align::Stretch => taffy::AlignItems::STRETCH,
    }
}

fn align_self(value: Align) -> taffy::AlignSelf {
    match value {
        Align::Start => taffy::AlignSelf::FLEX_START,
        Align::Center => taffy::AlignSelf::CENTER,
        Align::End => taffy::AlignSelf::FLEX_END,
        Align::Stretch => taffy::AlignSelf::STRETCH,
    }
}

fn rect_lp(value: EdgeInsets) -> taffy::Rect<LengthPercentage> {
    taffy::Rect {
        left: LengthPercentage::length(value.left),
        right: LengthPercentage::length(value.right),
        top: LengthPercentage::length(value.top),
        bottom: LengthPercentage::length(value.bottom),
    }
}

fn rect_lpa(value: EdgeInsets) -> taffy::Rect<LengthPercentageAuto> {
    taffy::Rect {
        left: LengthPercentageAuto::length(value.left),
        right: LengthPercentageAuto::length(value.right),
        top: LengthPercentageAuto::length(value.top),
        bottom: LengthPercentageAuto::length(value.bottom),
    }
}

/// Layout failure. The message is stable enough for logs, not for matching.
#[derive(Debug, Clone)]
pub struct LayoutError {
    message: String,
}

impl fmt::Display for LayoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for LayoutError {}

impl From<taffy::TaffyError> for LayoutError {
    fn from(value: taffy::TaffyError) -> Self {
        Self {
            message: value.to_string(),
        }
    }
}

/// Layout tree. Rebuild it when the node tree changes; M2 does not do incremental sync.
pub struct LayoutTree {
    inner: TaffyTree<u32>,
    nodes: Vec<taffy::NodeId>,
}

impl LayoutTree {
    pub fn new() -> Self {
        Self {
            inner: TaffyTree::new(),
            nodes: Vec::new(),
        }
    }

    /// A leaf whose size comes from its style (fixed size, percentage, aspect ratio).
    pub fn add_leaf(&mut self, style: LayoutStyle) -> LayoutId {
        let id = self.nodes.len() as u32;
        let node = self.inner.new_leaf(style.into()).expect("taffy leaf");
        self.nodes.push(node);
        LayoutId(id)
    }

    /// A leaf whose size must be measured (text, images with intrinsic size).
    /// The measure callback receives this id.
    pub fn add_leaf_measured(&mut self, style: LayoutStyle) -> LayoutId {
        let id = self.nodes.len() as u32;
        let node = self
            .inner
            .new_leaf_with_context(style.into(), id)
            .expect("taffy measured leaf");
        self.nodes.push(node);
        LayoutId(id)
    }

    pub fn add_node(&mut self, style: LayoutStyle, children: &[LayoutId]) -> LayoutId {
        let child_nodes: Vec<taffy::NodeId> = children
            .iter()
            .map(|child| self.nodes[child.index()])
            .collect();
        let id = self.nodes.len() as u32;
        let node = self
            .inner
            .new_with_children(style.into(), &child_nodes)
            .expect("taffy node");
        self.nodes.push(node);
        LayoutId(id)
    }

    pub fn set_style(&mut self, id: LayoutId, style: LayoutStyle) -> Result<(), LayoutError> {
        self.inner.set_style(self.nodes[id.index()], style.into())?;
        Ok(())
    }

    pub fn compute(
        &mut self,
        root: LayoutId,
        available: Size<f32>,
        mut measure: impl FnMut(LayoutId, KnownSize, Size<AvailableSpace>) -> Size<f32>,
    ) -> Result<(), LayoutError> {
        let root_node = self.nodes[root.index()];
        let available = taffy::Size {
            width: taffy::AvailableSpace::Definite(available.width),
            height: taffy::AvailableSpace::Definite(available.height),
        };
        self.inner.compute_layout_with_measure(
            root_node,
            available,
            |input, _node, context, style| match context {
                Some(id) => {
                    let id = *id;
                    let parent_width = input.parent_size.width;
                    compute_leaf_layout(
                        input,
                        style,
                        |_, _| 0.0,
                        |known, avail| {
                            let measured = measure(
                                LayoutId(id),
                                KnownSize {
                                    width: known.width,
                                    height: known.height,
                                    parent_width,
                                },
                                available_size(avail),
                            );
                            taffy::Size {
                                width: measured.width.max(0.0),
                                height: measured.height.max(0.0),
                            }
                        },
                    )
                }
                None => compute_leaf_layout(input, style, |_, _| 0.0, |_, _| taffy::Size::ZERO),
            },
        )?;
        Ok(())
    }

    pub fn layout(&self, id: LayoutId) -> Option<LayoutRect> {
        let layout = self.inner.layout(self.nodes[id.index()]).ok()?;
        Some(LayoutRect {
            x: layout.location.x,
            y: layout.location.y,
            width: layout.size.width,
            height: layout.size.height,
        })
    }

    pub fn clear(&mut self) {
        self.inner.clear();
        self.nodes.clear();
    }
}

impl Default for LayoutTree {
    fn default() -> Self {
        Self::new()
    }
}

fn available_size(value: taffy::Size<taffy::AvailableSpace>) -> Size<AvailableSpace> {
    {
        let (width, height) = (value.width, value.height);
        Size {
            width: match width {
                taffy::AvailableSpace::Definite(v) => AvailableSpace::Definite(v),
                taffy::AvailableSpace::MinContent => AvailableSpace::MinContent,
                taffy::AvailableSpace::MaxContent => AvailableSpace::MaxContent,
            },
            height: match height {
                taffy::AvailableSpace::Definite(v) => AvailableSpace::Definite(v),
                taffy::AvailableSpace::MinContent => AvailableSpace::MinContent,
                taffy::AvailableSpace::MaxContent => AvailableSpace::MaxContent,
            },
        }
    }
}

#[cfg(test)]
mod debug_style {
    #[test]
    fn conversion_sets_size() {
        let style: taffy::Style = super::LayoutStyle::new().size(50.0, 20.0).into();
        assert_eq!(style.size.width, taffy::Dimension::length(50.0));
    }
}
