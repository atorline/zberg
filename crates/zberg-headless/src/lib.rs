//! Headless primitives: overlay stack, popover placement, and menu state.
//! No window, no renderer, no events. The shell maps keys and pointers to these.

/// Opaque overlay identifier, created by the widget layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct OverlayId(pub u64);

#[derive(Clone, Copy)]
struct Layer {
    id: OverlayId,
    dismissible: bool,
}

/// Stack of open overlays. Escape closes only the top layer, and only if that
/// layer is dismissible; a non-dismissible modal blocks layers below it.
#[derive(Default)]
pub struct OverlayStack {
    layers: Vec<Layer>,
}

impl OverlayStack {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, id: OverlayId, dismissible: bool) {
        if self.layers.iter().any(|layer| layer.id == id) {
            return;
        }
        self.layers.push(Layer { id, dismissible });
    }

    pub fn close(&mut self, id: OverlayId) -> bool {
        let Some(index) = self.layers.iter().position(|layer| layer.id == id) else {
            return false;
        };
        self.layers.remove(index);
        true
    }

    /// Escape pressed: pop and return the top layer if it is dismissible.
    pub fn escape(&mut self) -> Option<OverlayId> {
        let top = self.layers.last()?;
        if !top.dismissible {
            return None;
        }
        self.layers.pop().map(|layer| layer.id)
    }

    pub fn top(&self) -> Option<OverlayId> {
        self.layers.last().map(|layer| layer.id)
    }

    pub fn contains(&self, id: OverlayId) -> bool {
        self.layers.iter().any(|layer| layer.id == id)
    }

    pub fn len(&self) -> usize {
        self.layers.len()
    }

    pub fn is_empty(&self) -> bool {
        self.layers.is_empty()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Top,
    Bottom,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Start,
    Center,
    End,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placement {
    pub side: Side,
    pub align: Align,
}

impl Placement {
    pub const fn new(side: Side, align: Align) -> Self {
        Self { side, align }
    }
}

/// Where a popover ended up after flipping and shifting inside the viewport.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Positioned {
    pub x: f32,
    pub y: f32,
    pub side: Side,
}

/// Place a popover relative to an anchor. Flips to the opposite side if the
/// preferred side overflows, then shifts to stay inside the viewport.
pub fn place_popover(
    anchor: Rect,
    size: (f32, f32),
    viewport: (f32, f32),
    placement: Placement,
) -> Positioned {
    let (width, height) = size;
    let (vw, vh) = viewport;

    let aligned_x = match placement.align {
        Align::Start => anchor.x,
        Align::Center => anchor.x + (anchor.width - width) * 0.5,
        Align::End => anchor.x + anchor.width - width,
    };
    let aligned_y = match placement.align {
        Align::Start => anchor.y,
        Align::Center => anchor.y + (anchor.height - height) * 0.5,
        Align::End => anchor.y + anchor.height - height,
    };

    let mut side = placement.side;
    let (mut x, mut y) = match side {
        Side::Bottom => (aligned_x, anchor.y + anchor.height),
        Side::Top => (aligned_x, anchor.y - height),
        Side::Right => (anchor.x + anchor.width, aligned_y),
        Side::Left => (anchor.x - width, aligned_y),
    };

    match side {
        Side::Bottom if y + height > vh && anchor.y - height >= 0.0 => {
            side = Side::Top;
            y = anchor.y - height;
        }
        Side::Top if y < 0.0 && anchor.y + anchor.height + height <= vh => {
            side = Side::Bottom;
            y = anchor.y + anchor.height;
        }
        Side::Right if x + width > vw && anchor.x - width >= 0.0 => {
            side = Side::Left;
            x = anchor.x - width;
        }
        Side::Left if x < 0.0 && anchor.x + anchor.width + width <= vw => {
            side = Side::Right;
            x = anchor.x + anchor.width;
        }
        _ => {}
    }

    let max_x = (vw - width).max(0.0);
    let max_y = (vh - height).max(0.0);
    Positioned {
        x: x.clamp(0.0, max_x),
        y: y.clamp(0.0, max_y),
        side,
    }
}

/// Keyboard state for a menu: roving active item plus open/close.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MenuState {
    count: usize,
    active: Option<usize>,
}

impl MenuState {
    pub fn new(count: usize) -> Self {
        Self {
            count,
            active: None,
        }
    }

    pub fn is_open(&self) -> bool {
        self.active.is_some()
    }

    pub fn active(&self) -> Option<usize> {
        self.active
    }

    pub fn open(&mut self) {
        self.active = if self.count == 0 { None } else { Some(0) };
    }

    /// Close and return the highlighted item, if any.
    pub fn select(&mut self) -> Option<usize> {
        let selected = self.active;
        self.active = None;
        selected
    }

    pub fn close(&mut self) {
        self.active = None;
    }

    /// Activate a specific item and close; returns the index when valid.
    pub fn activate(&mut self, index: usize) -> Option<usize> {
        if index < self.count {
            self.active = None;
            Some(index)
        } else {
            None
        }
    }

    pub fn set_count(&mut self, count: usize) {
        self.count = count;
        if count == 0 {
            self.active = None;
        } else if let Some(active) = self.active {
            self.active = Some(active.min(count - 1));
        }
    }

    pub fn next(&mut self) {
        if self.count == 0 {
            return;
        }
        self.active = Some(match self.active {
            Some(index) => (index + 1) % self.count,
            None => 0,
        });
    }

    pub fn prev(&mut self) {
        if self.count == 0 {
            return;
        }
        self.active = Some(match self.active {
            Some(0) | None => self.count - 1,
            Some(index) => index - 1,
        });
    }

    pub fn home(&mut self) {
        if self.count > 0 {
            self.active = Some(0);
        }
    }

    pub fn end(&mut self) {
        if self.count > 0 {
            self.active = Some(self.count - 1);
        }
    }
}
