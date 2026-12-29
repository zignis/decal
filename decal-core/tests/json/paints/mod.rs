use crate::case::{
    Case,
    check,
};

mod colors;
mod gradients;
mod images;
mod layers;
mod patterns;

/// A paint as the background of a node.
pub mod paint {
    use decal::prelude::*;
    use serde_json::{
        Value,
        json,
    };

    pub fn scene(paint: impl IntoPaintStack) -> Scene {
        Scene::new(Block::new().background(paint).finish())
    }

    pub fn json(json: Value) -> Value {
        json!({ "type": "block", "background": json })
    }
}

pub fn cases() -> Vec<Case> {
    [
        layers::cases(),
        colors::cases(),
        gradients::cases(),
        patterns::cases(),
        images::cases(),
    ]
    .into_iter()
    .flatten()
    .collect()
}

#[test]
fn paints_match_json_output() {
    check(cases());
}
