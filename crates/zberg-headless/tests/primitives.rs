use zberg_headless::{
    Align, MenuState, OverlayId, OverlayStack, Placement, Rect, Side, place_popover,
};

#[test]
fn escape_closes_top_dismissible_only() {
    let mut stack = OverlayStack::new();
    let (a, b) = (OverlayId(1), OverlayId(2));
    stack.push(a, true);
    stack.push(b, true);
    assert_eq!(stack.escape(), Some(b));
    assert_eq!(stack.escape(), Some(a));
    assert!(stack.is_empty());

    stack.push(a, true);
    stack.push(b, false);
    assert_eq!(stack.escape(), None);
    assert_eq!(stack.len(), 2);
    assert!(stack.close(b));
    assert_eq!(stack.escape(), Some(a));
}

#[test]
fn duplicate_push_ignored() {
    let mut stack = OverlayStack::new();
    stack.push(OverlayId(1), true);
    stack.push(OverlayId(1), true);
    assert_eq!(stack.len(), 1);
}

#[test]
fn popover_flips_and_shifts() {
    let anchor = Rect::new(100.0, 560.0, 80.0, 30.0);
    let p = place_popover(
        anchor,
        (160.0, 100.0),
        (800.0, 600.0),
        Placement::new(Side::Bottom, Align::Start),
    );
    assert_eq!((p.side, p.x, p.y), (Side::Top, 100.0, 460.0));

    let anchor = Rect::new(750.0, 100.0, 40.0, 20.0);
    let p = place_popover(
        anchor,
        (200.0, 100.0),
        (800.0, 600.0),
        Placement::new(Side::Bottom, Align::Start),
    );
    assert_eq!((p.side, p.x), (Side::Bottom, 600.0));

    let anchor = Rect::new(740.0, 100.0, 40.0, 20.0);
    let p = place_popover(
        anchor,
        (200.0, 100.0),
        (800.0, 600.0),
        Placement::new(Side::Right, Align::Start),
    );
    assert_eq!((p.side, p.x), (Side::Left, 540.0));
}

#[test]
fn menu_keyboard_wraps_and_selects() {
    let mut menu = MenuState::new(3);
    menu.open();
    assert_eq!(menu.active(), Some(0));
    menu.prev();
    assert_eq!(menu.active(), Some(2));
    menu.next();
    menu.end();
    assert_eq!(menu.active(), Some(2));
    menu.home();
    menu.next();
    assert_eq!(menu.select(), Some(1));
    assert!(!menu.is_open());

    let mut menu = MenuState::new(5);
    menu.end();
    menu.set_count(2);
    assert_eq!(menu.active(), Some(1));
    menu.set_count(0);
    assert_eq!(menu.active(), None);
    menu.next();
    assert_eq!(menu.active(), None);
}
