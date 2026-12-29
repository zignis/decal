use crate::case::{
    Case,
    check,
};
use decal::prelude::*;

/// The transform of a node.
pub mod transform {
    use decal::prelude::*;
    use serde_json::{
        Value,
        json,
    };

    pub fn scene(transform: Transform) -> Scene {
        Scene::new(Block::new().transform(transform).finish())
    }

    pub fn json(json: Value) -> Value {
        json!({ "type": "block", "transform": json })
    }
}

/// The transform of a gradient.
pub mod paint_transform {
    use decal::prelude::*;
    use serde_json::{
        Value,
        json,
    };

    pub fn scene(transform: GradientTransform) -> Scene {
        Scene::new(
            Block::new()
                .background(LinearGradient::new().transform(transform))
                .finish(),
        )
    }

    pub fn json(json: Value) -> Value {
        json!({ "type": "block", "background": { "type": "linear_gradient", "transform": json } })
    }
}

pub fn cases() -> Vec<Case> {
    let nodes = cases!(transform {
        Transform::new: Transform::new().rotate(0.0), { "rotate": 0 };
        Transform::matrix: Transform::matrix(1.0, 0.1, 0.2, 1.0, 5.0, 6.0),
            { "matrix": [1, 0.1, 0.2, 1, 5, 6] };
        Transform::matrix: Transform::matrix(1.0, 0.0, 0.0, 1.0, 5.0, 6.0).scale(2.0),
            [{ "matrix": [1, 0, 0, 1, 5, 6] }, { "scale": 2 }];
        Transform::translate: Transform::new().translate((4.0, 8.0)), { "translate": [4, 8] };
        Transform::translate: Transform::new().translate(4.0), { "translate": 4 };
        Transform::translate_x: Transform::new().translate_x(4.0), { "translate_x": 4 }
            => { "translate": [4, 0] };
        Transform::translate_y: Transform::new().translate_y(4.0), { "translate_y": 4 }
            => { "translate": [0, 4] };
        Transform::scale: Transform::new().scale((2.0, 0.5)), { "scale": [2, 0.5] };
        Transform::scale: Transform::new().scale(2.0), { "scale": 2 };
        Transform::scale_x: Transform::new().scale_x(2.0), { "scale_x": 2 }
            => { "scale": [2, 1] };
        Transform::scale_y: Transform::new().scale_y(2.0), { "scale_y": 2 }
            => { "scale": [1, 2] };
        Transform::rotate: Transform::new().rotate(45.0), { "rotate": 45 };
        Transform::rotate_origin: Transform::new().rotate_origin(45.0), { "rotate_origin": 45 };
        Transform::rotate_at: Transform::new().rotate_at(45.0, 1.0, 2.0),
            { "rotate_at": [45, 1, 2] };
        Transform::rotate_x: Transform::new().rotate_x(45.0), { "rotate_x": 45 };
        Transform::rotate_y: Transform::new().rotate_y(45.0), { "rotate_y": 45 };
        Transform::skew: Transform::new().skew((5.0, 10.0)), { "skew": [5, 10] };
        Transform::skew_x: Transform::new().skew_x(5.0), { "skew_x": 5 } => { "skew": [5, 0] };
        Transform::skew_y: Transform::new().skew_y(5.0), { "skew_y": 5 } => { "skew": [0, 5] };
        Transform::rotate:
            Transform::new().translate((1.0, 2.0)).rotate(3.0).rotate_x(4.0).scale(5.0),
            [{ "translate": [1, 2] }, { "rotate": 3 }, { "rotate_x": 4 }, { "scale": 5 }];
    });

    let paints = cases!(paint_transform {
        PaintTransform::new: GradientTransform::new().scale(2.0).scale(0.5),
            [{ "scale": 2 }, { "scale": 0.5 }] => null;
        PaintTransform::new: GradientTransform::new().translate(1.0),
            [{ "matrix": [1, 0, 0, 1, 0, 0] }, { "translate": 1 }]
            => { "matrix": [1, 0, 0, 1, 1, 1] };
        PaintTransform::from:
            GradientTransform::from(decal::usvg::Transform::from_row(1.0, 2.0, 3.0, 4.0, 5.0, 6.0)),
            { "matrix": [1, 2, 3, 4, 5, 6] };
        PaintTransform::translate: GradientTransform::new().translate((4.0, 8.0)),
            { "translate": [4, 8] } => { "matrix": [1, 0, 0, 1, 4, 8] };
        PaintTransform::translate_x: GradientTransform::new().translate_x(4.0),
            { "translate_x": 4 } => { "matrix": [1, 0, 0, 1, 4, 0] };
        PaintTransform::translate_y: GradientTransform::new().translate_y(4.0),
            { "translate_y": 4 } => { "matrix": [1, 0, 0, 1, 0, 4] };
        PaintTransform::scale: GradientTransform::new().scale((2.0, 0.5)),
            { "scale": [2, 0.5] } => { "matrix": [2, 0, 0, 0.5, 0, 0] };
        PaintTransform::scale_x: GradientTransform::new().scale_x(2.0),
            { "scale_x": 2 } => { "matrix": [2, 0, 0, 1, 0, 0] };
        PaintTransform::scale_y: GradientTransform::new().scale_y(2.0),
            { "scale_y": 2 } => { "matrix": [1, 0, 0, 2, 0, 0] };
        PaintTransform::rotate: GradientTransform::new().rotate(90.0).rotate(-90.0),
            [{ "rotate": 90 }, { "rotate": -90 }] => null;
        // sine of 180 degrees is not exactly 0 for an `f32`
        PaintTransform::rotate_at: GradientTransform::new().rotate_at(180.0, 1.0, 2.0),
            { "rotate_at": [180, 1, 2] }
            => { "matrix": [-1, -8.742278e-8, 8.742278e-8, -1, 1.9999998, 4] };
        PaintTransform::skew: GradientTransform::new().skew((45.0, 0.0)),
            { "skew": [45, 0] } => { "matrix": [1, 0, 1, 1, 0, 0] };
        PaintTransform::skew_x: GradientTransform::new().skew_x(45.0),
            { "skew_x": 45 } => { "matrix": [1, 0, 1, 1, 0, 0] };
        PaintTransform::skew_y: GradientTransform::new().skew_y(45.0),
            { "skew_y": 45 } => { "matrix": [1, 1, 0, 1, 0, 0] };
    });

    nodes.into_iter().chain(paints).collect()
}

#[test]
fn transforms_match_json_output() {
    check(cases());
}
