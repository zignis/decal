use crate::case::{
    Case,
    check,
};

mod appearance;
mod borders;
mod containers;
mod edges;
mod images;
mod layout;
mod paths;
mod sizes;
mod text;
mod typography;

/// A node as it is.
pub mod node {
    use decal::prelude::*;
    use serde_json::Value;

    pub fn scene(node: impl Drawable) -> Scene {
        Scene::new(node.finish())
    }

    pub fn json(json: Value) -> Value {
        json
    }
}

pub fn cases() -> Vec<Case> {
    [
        containers::cases(),
        text::cases(),
        images::cases(),
        paths::cases(),
        sizes::cases(),
        edges::cases(),
        borders::cases(),
        layout::cases(),
        appearance::cases(),
        typography::cases(),
    ]
    .into_iter()
    .flatten()
    .collect()
}

#[test]
fn nodes_match_json_output() {
    check(cases());
}
