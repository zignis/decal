mod forms;
mod numbers;
mod round_trips;

use crate::case::{
    Case,
    check,
    compare,
};
use decal::prelude::*;
use serde_json::Value;

/// A scene as it is.
pub mod scene {
    use decal::prelude::*;
    use serde_json::Value;

    pub fn scene(scene: Scene) -> Scene {
        scene
    }

    pub fn json(json: Value) -> Value {
        json
    }
}

pub fn cases() -> Vec<Case> {
    cases!(scene {
        Scene::new: Scene::new(Row::new().finish()), { "type": "row" };
        Scene::new: Scene::new(Row::new().finish()),
            { "$schema": "https://raw.githubusercontent.com/zignis/decal/main/decal.schema.json", "type": "row" }
            => { "type": "row" };
        Drawable::finish: Scene::new(Block::new().finish()), { "type": "block" };
        Scene::root_id: {
                let mut scene = Scene::new(Row::new().finish());
                let root = scene.root_id();
                scene.append_child(root, Text::new("a").finish());
                scene
            },
            { "type": "row", "children": [{ "type": "text", "content": "a" }] };
        NodeId::from: {
                let mut scene = Scene::new(Row::new().finish());
                scene.append_child(NodeId::from(0), Text::new("a").finish());
                scene
            },
            { "type": "row", "children": [{ "type": "text", "content": "a" }] };
        Scene::append_child: {
                let mut scene = Scene::new(Row::new().finish());
                let column = scene.append_child(scene.root_id(), Column::new().finish());
                scene.append_child(column, Text::new("a").finish());
                scene.append_child(scene.root_id(), Text::new("b").finish());
                scene
            },
            {
                "type": "row",
                "children": [
                    { "type": "column", "children": [{ "type": "text", "content": "a" }] },
                    { "type": "text", "content": "b" },
                ],
            };
        Scene::append_scene: {
                let mut scene = Scene::new(Row::new().finish());
                scene.append_scene(scene.root_id(), decal! { Column { Text("a") } });
                scene
            },
            {
                "type": "row",
                "children": { "type": "column", "children": { "type": "text", "content": "a" } },
            }
            => {
                "type": "row",
                "children": [{ "type": "column", "children": [{ "type": "text", "content": "a" }] }],
            };
        decal::decal: decal! {
                Column {
                    Text("decal").font_size(24.0)
                    Row {
                        for size in [20, 30] {
                            Block {}.size(size).background(rgb(0xff0000))
                        }
                    }
                    .gap(8)
                }
                .size((400, 300))
                .padding(16)
            },
            {
                "type": "column",
                "size": [400, 300],
                "padding": 16,
                "children": [
                    { "type": "text", "content": "decal", "font_size": 24 },
                    {
                        "type": "row",
                        "gap": 8,
                        "children": [
                            { "type": "block", "size": 20, "background": "red" },
                            { "type": "block", "size": 30, "background": "red" },
                        ],
                    },
                ],
            }
            => {
                "type": "column",
                "width": 400,
                "height": 300,
                "padding": 16,
                "children": [
                    { "type": "text", "content": "decal", "font_size": 24 },
                    {
                        "type": "row",
                        "gap": 8,
                        "children": [
                            { "type": "block", "width": 20, "height": 20, "background": "#ff0000" },
                            { "type": "block", "width": 30, "height": 30, "background": "#ff0000" },
                        ],
                    },
                ],
            };
        decal::text: Scene::new(
                Text::new(text! {
                    "a ",
                    ("b", { weight: FontWeight::Bold, color: rgb(0x0000ff) }),
                    ("c", { hidden: true }),
                })
                .finish()
            ),
            {
                "type": "text",
                "content": [
                    "a ",
                    { "content": "b", "weight": "bold", "color": "#0000ff" },
                    { "content": "c", "hidden": true },
                ],
            };

        // children and spans inherit the typography of a node
        TextStyle::font_size: decal! {
                Column {
                    Text("a")
                    Row {
                        Text(text! { "b", ("c", { size: 30.0 }), ("d", { size: 10.0 }) })
                            .font_size(10.0)
                    }
                }
                .color(rgb(0xff0000))
                .font_size(20.0)
            },
            {
                "type": "column",
                "color": "#ff0000",
                "font_size": 20,
                "children": [
                    { "type": "text", "content": "a" },
                    {
                        "type": "row",
                        "children": [{
                            "type": "text",
                            "content": ["b", { "content": "c", "size": 30 }, "d"],
                            "font_size": 10,
                        }],
                    },
                ],
            };
    })
}

#[test]
fn scenes_match_json_output() {
    check(cases());
}

/// Reads a scene from JSON.
fn read(json: Value) -> Scene {
    serde_json::from_str(&json.to_string()).unwrap()
}

/// Returns the JSON of nodes that are inside each other.
fn nested(depth: usize) -> String {
    let start = r#"{ "type": "row", "children": ["#.repeat(depth);
    let end = "] }".repeat(depth);
    format!(r#"{start}{{ "type": "row" }}{end}"#)
}

#[test]
fn deep_scenes_are_read_and_written() {
    let scene: Scene = serde_json::from_str(&nested(60)).unwrap();
    assert_eq!(scene.node_count(), 61);

    let read: Scene = serde_json::from_str(&serde_json::to_string(&scene).unwrap()).unwrap();
    assert_eq!(compare(&read, &scene), Ok(()));
}

#[test]
fn too_deep_scenes_throw() {
    let error = serde_json::from_str::<Scene>(&nested(10_000)).unwrap_err();
    assert!(error.to_string().contains("recursion limit exceeded"));
}
