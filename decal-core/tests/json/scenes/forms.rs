use super::read;
use crate::case::{
    compare,
    write,
};
use decal::prelude::*;
use serde_json::json;

/// Returns all orders of the entries of an object.
fn orders(entries: &[&str]) -> Vec<Vec<String>> {
    if entries.is_empty() {
        return vec![Vec::new()];
    }

    let mut orders = Vec::new();

    for (idx, entry) in entries.iter().enumerate() {
        let mut others = entries.to_vec();
        others.remove(idx);

        for mut order in self::orders(&others) {
            order.insert(0, entry.to_string());
            orders.push(order);
        }
    }

    orders
}

#[test]
fn keys_have_no_order() {
    let native = decal! {
        Row {
            Path(PathData::polygon([(0.0, 0.0), (9.0, 0.0), (9.0, 9.0)]))
                .fill(LinearGradient::new().stop((0.0, rgb(0xff0000))))
        }
        .size((100, 50))
        .background(rgb(0x0000ff).into_layer().opacity(0.5))
    };

    for order in orders(&[
        r#""type": "row""#,
        r#""width": 100"#,
        r#""height": 50"#,
        r#""background": { "opacity": 0.5, "paint": "blue", "type": "layer" }"#,
        r#""children": [{
            "fill": { "stops": [{ "color": "red" }], "type": "linear_gradient" },
            "data": "M0 0H9V9Z",
            "type": "path"
        }]"#,
    ]) {
        let json = format!("{{ {} }}", order.join(", "));
        let scene: Scene = serde_json::from_str(&json).unwrap();
        assert_eq!(compare(&scene, &native), Ok(()), "{json}");
    }
}

#[test]
fn keys_with_fewer_sides_win() {
    for (entries, expected) in [
        (
            [
                r#""padding": 1"#,
                r#""padding_x": 2"#,
                r#""padding_left": 3"#,
            ],
            json!({ "type": "row", "padding": [1, 2, 1, 3] }),
        ),
        (
            [
                r#""margin": [1, 2]"#,
                r#""margin_y": 3"#,
                r#""margin_top": "auto""#,
            ],
            json!({ "type": "row", "margin": ["auto", 2, 3] }),
        ),
        (
            [
                r#""border_width": 1"#,
                r#""border_x_width": [2, 3]"#,
                r#""border_right_width": 4"#,
            ],
            json!({ "type": "row", "border_width": [1, 4, 1, 2] }),
        ),
        (
            [
                r#""corner_radius": 1"#,
                r#""corner_top_left_radius": 2"#,
                r#""corner_bottom_left_radius": 3"#,
            ],
            json!({ "type": "row", "corner_radius": [2, 1, 1, 3] }),
        ),
        (
            [r#""size": 1"#, r#""width": 2"#, r#""max_size": 3"#],
            json!({ "type": "row", "width": 2, "height": 1, "max_width": 3, "max_height": 3 }),
        ),
        (
            [
                r#""min_size": [1, 2]"#,
                r#""min_height": 3"#,
                r#""max_height": 4"#,
            ],
            json!({ "type": "row", "min_width": 1, "min_height": 3, "max_height": 4 }),
        ),
        (
            [
                r#""overflow": "hidden""#,
                r#""overflow_y": "visible""#,
                r#""gap": 1"#,
            ],
            json!({ "type": "row", "overflow": ["hidden", "visible"], "gap": 1 }),
        ),
        // a key without a value does not win
        (
            [
                r#""padding": 1"#,
                r#""padding_x": null"#,
                r#""padding_left": 3"#,
            ],
            json!({ "type": "row", "padding": [1, 1, 1, 3] }),
        ),
    ] {
        for order in orders(&entries) {
            let json = format!(r#"{{ "type": "row", {} }}"#, order.join(", "));
            let scene: Scene = serde_json::from_str(&json).unwrap();
            assert_eq!(write(&scene), expected, "{json}");
        }
    }
}

#[test]
fn list_with_one_value_is_the_same_as_the_value() {
    let single = read(json!({
        "type": "row",
        "size": 100,
        "background": "red",
        "border": { "type": "layer", "paint": "blue", "opacity": 0.5 },
        "padding": 4,
        "margin_x": 4,
        "corner_radius": 4,
        "overflow": "hidden",
        "gap": 4,
        "transform": { "scale": 2 },
        "fx": { "primitives": [{ "type": "gaussian_blur", "std_deviation": 4 }] },
        "backdrop_fx": { "blur": 4 },
        "children": { "type": "text", "content": { "content": "a", "size": 4 }, "stencil": "red" },
    }));

    let list = read(json!({
        "type": "row",
        "size": [100],
        "background": ["red"],
        "border": [{ "type": "layer", "paint": "blue", "opacity": 0.5 }],
        "padding": [4],
        "margin_x": [4],
        "corner_radius": [4],
        "overflow": ["hidden"],
        "gap": [4],
        "transform": [{ "scale": [2] }],
        "fx": [{ "primitives": [{ "type": "gaussian_blur", "std_deviation": [4] }] }],
        "backdrop_fx": [{ "blur": 4 }],
        "children": [{
            "type": "text",
            "content": [{ "content": "a", "size": 4 }],
            "stencil": ["red"],
        }],
    }));

    assert_eq!(compare(&single, &list), Ok(()));
}

#[test]
fn empty_list_is_the_same_as_no_key() {
    let empty = json!({
        "type": "row",
        "background": [],
        "border": [],
        "transform": [],
        "fx": [],
        "backdrop_fx": [],
        "children": [],
    });

    assert_eq!(
        compare(&read(empty), &Scene::new(Row::new().finish())),
        Ok(())
    );
}
