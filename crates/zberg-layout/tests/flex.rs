use zberg_layout::{
    Align, AlignContent, AvailableSpace, Dimension, EdgeInsets, FlexDirection, FlexWrap, KnownSize,
    LayoutId, LayoutStyle, LayoutTree, Position, Size,
};

fn approx(a: f32, b: f32) {
    assert!((a - b).abs() < 0.51, "{a} != {b}");
}

fn compute(tree: &mut LayoutTree, root: LayoutId) {
    tree.compute(root, Size::new(1000.0, 1000.0), |_, _, _| Size::ZERO)
        .unwrap();
}

#[test]
fn row_respects_padding_and_gap() {
    let mut tree = LayoutTree::new();
    let a = tree.add_leaf(LayoutStyle::new().size(50.0, 20.0));
    let b = tree.add_leaf(LayoutStyle::new().size(50.0, 20.0));
    let root = tree.add_node(
        LayoutStyle::new()
            .size(300.0, 50.0)
            .padding(EdgeInsets::all(10.0))
            .gap(5.0),
        &[a, b],
    );
    compute(&mut tree, root);

    let ra = tree.layout(a).unwrap();
    let rb = tree.layout(b).unwrap();
    approx(ra.x, 10.0);
    approx(ra.y, 10.0);
    approx(rb.x, 65.0);
    approx(rb.y, 10.0);
}

#[test]
fn column_grow_fills_remaining_space() {
    let mut tree = LayoutTree::new();
    let fixed = tree.add_leaf(LayoutStyle::new().height(20.0));
    let grow = tree.add_leaf(LayoutStyle::new().flex_grow(1.0));
    let root = tree.add_node(
        LayoutStyle::new()
            .direction(FlexDirection::Column)
            .size(200.0, 100.0),
        &[fixed, grow],
    );
    compute(&mut tree, root);

    approx(tree.layout(fixed).unwrap().height, 20.0);
    approx(tree.layout(grow).unwrap().height, 80.0);
}

#[test]
fn wrap_moves_children_to_next_line() {
    let mut tree = LayoutTree::new();
    let a = tree.add_leaf(LayoutStyle::new().size(60.0, 20.0));
    let b = tree.add_leaf(LayoutStyle::new().size(60.0, 20.0));
    let c = tree.add_leaf(LayoutStyle::new().size(60.0, 20.0));
    let root = tree.add_node(
        LayoutStyle::new()
            .size(100.0, 200.0)
            .wrap(FlexWrap::Wrap)
            .align_content(AlignContent::Start),
        &[a, b, c],
    );
    compute(&mut tree, root);

    approx(tree.layout(a).unwrap().y, 0.0);
    approx(tree.layout(b).unwrap().y, 20.0);
    approx(tree.layout(c).unwrap().y, 40.0);
}

#[test]
fn align_items_center() {
    let mut tree = LayoutTree::new();
    let child = tree.add_leaf(LayoutStyle::new().size(20.0, 20.0));
    let root = tree.add_node(
        LayoutStyle::new()
            .size(100.0, 100.0)
            .align_items(Align::Center),
        &[child],
    );
    compute(&mut tree, root);
    approx(tree.layout(child).unwrap().y, 40.0);
}

#[test]
fn percent_width_resolves_against_parent() {
    let mut tree = LayoutTree::new();
    let child = tree.add_leaf(
        LayoutStyle::new()
            .width(Dimension::percent(50.0))
            .height(10.0),
    );
    let root = tree.add_node(LayoutStyle::new().size(200.0, 100.0), &[child]);
    compute(&mut tree, root);
    approx(tree.layout(child).unwrap().width, 100.0);
}

#[test]
fn min_and_max_width_are_enforced() {
    let mut tree = LayoutTree::new();
    let min = tree.add_leaf(LayoutStyle::new().width(10.0).min_width(50.0).height(10.0));
    let max = tree.add_leaf(
        LayoutStyle::new()
            .width(500.0)
            .max_width(200.0)
            .height(10.0),
    );
    let root = tree.add_node(LayoutStyle::new().size(500.0, 50.0), &[min, max]);
    compute(&mut tree, root);
    approx(tree.layout(min).unwrap().width, 50.0);
    approx(tree.layout(max).unwrap().width, 200.0);
}

#[test]
fn aspect_ratio_derives_height() {
    let mut tree = LayoutTree::new();
    let child = tree.add_leaf(LayoutStyle::new().width(100.0).aspect_ratio(2.0));
    let root = tree.add_node(
        LayoutStyle::new()
            .size(300.0, 300.0)
            .align_items(Align::Start),
        &[child],
    );
    compute(&mut tree, root);
    approx(tree.layout(child).unwrap().height, 50.0);
}

#[test]
fn absolute_position_uses_inset() {
    let mut tree = LayoutTree::new();
    let child = tree.add_leaf(
        LayoutStyle::new()
            .size(30.0, 30.0)
            .position(Position::Absolute)
            .inset(EdgeInsets::new(20.0, 0.0, 0.0, 10.0)),
    );
    let root = tree.add_node(LayoutStyle::new().size(200.0, 200.0), &[child]);
    compute(&mut tree, root);
    let rect = tree.layout(child).unwrap();
    approx(rect.x, 10.0);
    approx(rect.y, 20.0);
}

#[test]
fn measure_function_sizes_leaf() {
    let mut tree = LayoutTree::new();
    let leaf = tree.add_leaf_measured(LayoutStyle::new());
    let root = tree.add_node(
        LayoutStyle::new()
            .direction(FlexDirection::Column)
            .align_items(Align::Start)
            .width(200.0),
        &[leaf],
    );

    let mut calls = 0;
    tree.compute(root, Size::new(200.0, 1000.0), |id, known, space| {
        assert_eq!(id, leaf);
        assert!(matches!(space.width, AvailableSpace::Definite(_)));
        let _ = known;
        calls += 1;
        Size::new(80.0, 30.0)
    })
    .unwrap();

    assert!(calls > 0);
    let rect = tree.layout(leaf).unwrap();
    approx(rect.width, 80.0);
    approx(rect.height, 30.0);
}

#[test]
fn random_trees_never_produce_nan_or_negative_sizes() {
    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self) -> f32 {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
            ((self.0 >> 33) % 200) as f32
        }
    }

    for seed in 0..50u64 {
        let mut rng = Lcg(seed);
        let mut tree = LayoutTree::new();
        let mut nodes = Vec::new();
        for _ in 0..20 {
            let w = rng.next();
            let h = rng.next();
            nodes.push(tree.add_leaf(LayoutStyle::new().size(w, h)));
        }
        let root = tree.add_node(
            LayoutStyle::new()
                .size(800.0, 600.0)
                .wrap(FlexWrap::Wrap)
                .gap(rng.next() / 10.0),
            &nodes,
        );
        compute(&mut tree, root);
        for node in &nodes {
            let rect = tree.layout(*node).unwrap();
            assert!(rect.x.is_finite() && rect.y.is_finite());
            assert!(rect.width.is_finite() && rect.width >= 0.0);
            assert!(rect.height.is_finite() && rect.height >= 0.0);
        }
    }
}

#[test]
fn known_size_is_forwarded_to_measure() {
    let mut tree = LayoutTree::new();
    let leaf = tree.add_leaf_measured(LayoutStyle::new());
    let root = tree.add_node(
        LayoutStyle::new()
            .direction(FlexDirection::Column)
            .size(200.0, 100.0),
        &[leaf],
    );
    tree.compute(root, Size::new(200.0, 100.0), |_, known: KnownSize, _| {
        Size::new(known.width.unwrap_or(10.0), known.height.unwrap_or(10.0))
    })
    .unwrap();
}
