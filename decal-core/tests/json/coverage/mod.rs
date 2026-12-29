//! Public API coverage.

use crate::{
    all_cases,
    schema::{
        SCHEMA,
        is_valid,
    },
};
use api::{
    Api,
    builders,
    capabilities,
    macros,
};
use decal::prelude::Scene;
use serde_json::{
    Map,
    Value,
    json,
};
use std::collections::BTreeSet;

pub mod api;

/// The types & items of public API that cannot be a part of a scene.
const NOT_IN_SCENES: &[&str] = &[
    // render a scene
    "DEFAULT_FETCH_TIMEOUT",
    "DEFAULT_DEBUG_BLOCK_OUTLINE_COLOR",
    "DEFAULT_DEBUG_TEXT_OUTLINE_COLOR",
    "Engine",
    "EngineOptions",
    "FontRegistry",
    "ImageOptions",
    "RasterizeOptions",
    "SvgDimensions",
    "VectorizeOptions",
    // errors of the engine
    "RasterizeError",
    "TextVectorizeError",
    "VectorizeError",
    // only return a value
    "ImageSource::as_href",
    "PaintTransform::is_identity",
    "Scene::node_count",
    "Size::height",
    "Size::width",
    // created by `CompositeOperator::arithmetic`
    "CompositeOperator::Arithmetic",
    // called by `FilterContext::merge`
    "MergeInputs",
    // cannot be used by other crates
    "HasFilterRegion",
    "Sealed",
];

/// Returns `true` if a name in [`NOT_IN_SCENES`] is the item or its type.
fn is_same_item(name: &str, item: &str) -> bool {
    item.strip_prefix(name)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
}

#[test]
fn every_public_item_has_a_case() {
    let mut items = Api::read().items;
    items.extend(macros());
    let mut unused = Vec::new();

    for name in NOT_IN_SCENES {
        let len = items.len();
        items.retain(|item| !is_same_item(name, item));

        if items.len() == len {
            unused.push(name);
        }
    }

    let cases: BTreeSet<_> = all_cases()
        .iter()
        .map(|case| case.item.to_string())
        .collect();
    let missing: Vec<_> = items.difference(&cases).collect();
    let unknown: Vec<_> = cases.difference(&items).collect();

    assert!(missing.is_empty(), "items without a case: {missing:#?}");
    assert!(unknown.is_empty(), "cases without an item: {unknown:#?}");
    assert!(unused.is_empty(), "exceptions without an item: {unused:#?}");
}

/// Returns the names in a piece of code.
fn words(code: &str) -> BTreeSet<&str> {
    code.split(|c: char| !c.is_alphanumeric() && c != '_')
        .collect()
}

#[test]
fn cases_use_their_item() {
    for case in all_cases() {
        let name = case.item.rsplit("::").next().unwrap();
        let name = name.trim_start_matches("r#");
        assert!(
            words(case.code).contains(name),
            "`{}` is not used in {}",
            case.item,
            case.code
        );
    }
}

/// Returns the JSON of a node with only the keys that it needs.
fn empty_node(builder: &str) -> Map<String, Value> {
    let json = match builder {
        "Text" => json!({ "type": "text", "content": "" }),
        "Image" => json!({ "type": "image", "source": "", "intrinsic_size": 1 }),
        "Path" => json!({ "type": "path", "data": "" }),
        _ => json!({ "type": builder.to_lowercase() }),
    };

    json.as_object().unwrap().clone()
}

/// A node has a property if and only if its builder has the method.
#[test]
fn nodes_have_the_properties_of_their_builders() {
    let builders = builders();
    let mut capabilities = capabilities();
    assert_eq!(builders.len(), 8);

    for case in all_cases() {
        let Some((owner, _)) = case.item.split_once("::") else {
            continue;
        };

        if !capabilities.contains(owner) && !builders.contains_key(owner) {
            continue;
        }

        let mut properties = case.input.as_object().unwrap().clone();

        properties.retain(|key, _| {
            let is_needed = match owner {
                "Text" => key == "content",
                "Image" => {
                    ["source", "width", "height", "size", "intrinsic_size"].contains(&key.as_str())
                }
                "Path" => key == "data",
                _ => false,
            };

            key != "type" && !is_needed
        });

        // cases with several props also have one for each of them
        if properties.len() != 1 {
            continue;
        }

        for (builder, methods) in &builders {
            let mut json = empty_node(builder);
            json.extend(properties.clone());
            let json = Value::Object(json);

            let has_property = if properties.contains_key("flex_direction") {
                // it is an arg of `Flex::new`
                builder == "Block" || builder == "Flex"
            } else {
                builder == owner || methods.contains(owner)
            };

            match serde_json::from_value::<Scene>(json.clone()) {
                Ok(_) => assert!(has_property, "{json} should not be valid"),
                Err(error) => {
                    let (key, _) = properties.iter().next().unwrap();
                    let expected = format!("`{}` has no property `{key}`", builder.to_lowercase());
                    assert!(!has_property, "{json} should be valid: {error}");
                    assert_eq!(error.to_string(), expected);
                }
            }

            assert_eq!(is_valid(&json), has_property, "{json} in the schema");
        }

        capabilities.remove(owner);
    }

    assert!(capabilities.is_empty(), "no case has only {capabilities:?}");
}

/// Calls a function with a JSON value and all values inside of it.
fn visit<'a>(json: &'a Value, function: &mut impl FnMut(&'a Value)) {
    function(json);
    match json {
        Value::Array(values) => values.iter().for_each(|value| visit(value, function)),
        Value::Object(object) => object.values().for_each(|value| visit(value, function)),
        _ => {}
    }
}

/// The schema of an object with its keys.
struct ObjectSchema<'a> {
    schema: &'a Value,
    keys: BTreeSet<&'a String>,
}

/// Returns the schemas of all objects.
fn object_schemas() -> Vec<ObjectSchema<'static>> {
    let mut schemas = Vec::new();

    visit(&SCHEMA, &mut |schema| {
        if let Some(properties) = schema["properties"].as_object()
            && schema["additionalProperties"] == false
        {
            schemas.push(ObjectSchema {
                schema,
                keys: properties.keys().collect(),
            });
        }
    });

    schemas
}

/// The schema has no keys that are not a part of the public API.
#[test]
fn cases_use_all_keys_of_the_schema() {
    let cases = all_cases();
    let mut objects = Vec::new();

    for case in &cases {
        visit(&case.input, &mut |json| objects.extend(json.as_object()));
    }

    for ObjectSchema { schema, mut keys } in object_schemas() {
        // keys of nodes are compared with the methods of their builders
        let is_node = keys.contains(&"$schema".to_string());
        let object_type = &schema["properties"]["type"]["const"];

        for object in &objects {
            let is_same_type = object.get("type").unwrap_or(&Value::Null) == object_type;
            let is_known = |key: &String| schema["properties"].get(key).is_some();

            if is_node || is_same_type && object.keys().all(is_known) {
                keys.retain(|key| !object.contains_key(*key));
            }
        }

        assert!(
            keys.is_empty(),
            "{} has keys without a case: {keys:?}",
            schema["title"]
        );
    }
}

/// The schema has no values that are not a part of the public API.
#[test]
fn cases_use_all_values_of_the_schema() {
    let cases = all_cases();
    let mut used = BTreeSet::new();

    for case in &cases {
        visit(&case.input, &mut |json| used.extend(json.as_str()));
    }

    let mut values = BTreeSet::new();

    visit(&SCHEMA, &mut |schema| {
        values.extend(schema["const"].as_str());

        for value in schema["enum"].as_array().into_iter().flatten() {
            values.extend(value.as_str());
        }
    });

    let unused: Vec<_> = values.difference(&used).collect();
    assert!(values.len() > 100);
    assert!(unused.is_empty(), "values without a case: {unused:?}");
}
