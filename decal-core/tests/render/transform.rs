use crate::{
    rasterize,
    vectorize,
};
use decal::prelude::*;

#[test]
fn skips_nodes_seen_edge_on() {
    let mut scene = Scene::new(Block::new().size((20, 20)).finish());
    let transforms = [
        Transform::new().rotate_y(90.0),
        Transform::new().rotate_x(90.0),
        Transform::new().scale(0.0),
    ];

    for transform in transforms {
        let child = Block::new()
            .size((20, 20))
            .background(Color::rgb(255, 0, 0))
            .transform(transform)
            .finish();
        let grandchild = Block::new()
            .size(10)
            .background(Color::rgb(0, 0, 255))
            .finish();
        let id = scene.append_child(scene.root_id(), child);
        scene.append_child(id, grandchild);
    }

    // nodes after skipped ones are still drawn
    let sibling = Block::new()
        .size((20, 20))
        .background(Color::rgb(0, 255, 0))
        .finish();
    scene.append_child(scene.root_id(), sibling);

    let (svg, _) = vectorize(&scene);

    assert!(!svg.contains("rgb(255,0,0)"));
    assert!(!svg.contains("rgb(0,0,255)"));
    assert!(svg.contains("rgb(0,255,0)"));
}

#[test]
fn rasterizes_rotated_nodes() {
    let scene = Scene::new(
        Block::new()
            .size((20, 20))
            .background(Color::rgb(255, 0, 0))
            .transform(Transform::new().rotate_x(60.0))
            .finish(),
    );

    let pixmap = rasterize(&scene);
    let alpha = |y: u32| pixmap.pixel(10, y).unwrap().alpha();
    assert_eq!((alpha(4), alpha(5), alpha(14), alpha(15)), (0, 255, 255, 0));
}
