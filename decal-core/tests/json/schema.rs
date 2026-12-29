use decal::prelude::Scene;
use jsonschema::{
    Validator,
    meta,
};
use schemars::schema_for;
use serde::Deserialize;
use serde_json::Value;
use std::sync::LazyLock;

pub static SCHEMA: LazyLock<Value> = LazyLock::new(|| schema_for!(Scene).to_value());

static VALIDATOR: LazyLock<Validator> =
    LazyLock::new(|| jsonschema::validator_for(&SCHEMA).unwrap());

/// Parts of the errors that a schema can't describe.
const ONLY_FOR_THE_READER: &[&str] = &[
    r#"a CSS color, found ""#,
    r#"a CSS color or a paint object, found ""#,
    "invalid path data",
    "path data has a number that is too large",
    "no earlier primitive has the result",
    "`matrix` must be the first transform",
    "`image` needs a `width` and `height`",
    // schema has no limits for the size of large numbers
    "found 1e39",
    "found 4294967296",
];

/// Returns `true` if a scene is valid in the schema.
pub fn is_valid(json: &Value) -> bool {
    VALIDATOR.is_valid(json)
}

/// Checks that a scene is valid in the schema if and only if it can be read.
pub fn compare(json: &Value) -> Result<(), String> {
    match (is_valid(json), Scene::deserialize(json)) {
        (true, Ok(_)) | (false, Err(_)) => Ok(()),
        (false, Ok(_)) => Err(format!("{json} is not valid in the schema")),
        (true, Err(error)) => {
            let message = error.to_string();

            if ONLY_FOR_THE_READER
                .iter()
                .any(|text| message.contains(text))
            {
                Ok(())
            } else {
                Err(format!("{json} is only valid in the schema: {message}"))
            }
        }
    }
}

#[test]
fn the_schema_is_valid() {
    meta::validate(&SCHEMA).unwrap();
}

/// Checks the schema with the scenes of all cases.
#[cfg(feature = "grid")]
mod all_scenes {
    use super::*;
    use crate::{
        all_cases,
        case,
    };
    use serde_json::json;
    use std::collections::HashSet;

    /// Changes every value of every case.
    #[test]
    fn agrees_with_the_reader() {
        let mut scenes = HashSet::new();
        let mut failures = Vec::new();

        for case in all_cases() {
            for path in paths(&case.input) {
                for value in variations(case.input.pointer(&path).unwrap()) {
                    let mut json = case.input.clone();
                    *json.pointer_mut(&path).unwrap() = value;

                    if scenes.insert(json.to_string()) {
                        failures.extend(compare(&json).err());
                    }
                }
            }
        }

        println!("{} scenes", scenes.len());
        assert!(failures.is_empty(), "\n{}\n", failures.join("\n"));
    }

    #[test]
    fn null_is_the_same_as_no_key() {
        let mut failures = Vec::new();

        for case in all_cases() {
            for path in paths(&case.input) {
                let Some((object, key)) = path.rsplit_once('/') else {
                    continue;
                };

                let mut with_null = case.input.clone();
                let Some(object) = with_null.pointer_mut(object).unwrap().as_object_mut() else {
                    continue;
                };

                object.insert(key.to_string(), Value::Null);

                let mut without_key = case.input.clone();
                let (object, _) = path.rsplit_once('/').unwrap();

                without_key
                    .pointer_mut(object)
                    .unwrap()
                    .as_object_mut()
                    .unwrap()
                    .remove(key);

                match (
                    Scene::deserialize(&with_null),
                    Scene::deserialize(&without_key),
                ) {
                    (Ok(scene), Ok(expected)) => {
                        failures.extend(case::compare(&scene, &expected).err());
                    }
                    (Err(_), Err(_)) => {}
                    _ => failures.push(format!("{with_null} and {without_key}")),
                }
            }
        }

        assert!(failures.is_empty(), "\n{}\n", failures.join("\n"));
    }

    /// Returns the paths of a value and all values in it.
    fn paths(json: &Value) -> Vec<String> {
        let mut paths = vec![String::new()];
        let mut add = |name: &str, value| {
            for path in self::paths(value) {
                paths.push(format!("/{name}{path}"));
            }
        };

        match json {
            Value::Array(values) => {
                for (idx, value) in values.iter().enumerate() {
                    add(&idx.to_string(), value);
                }
            }
            Value::Object(entries) => {
                for (key, value) in entries {
                    add(key, value);
                }
            }
            _ => {}
        }

        paths
    }

    /// Returns values that are often not valid in the place of a value.
    fn variations(value: &Value) -> Vec<Value> {
        let mut variations = vec![
            json!(null),
            json!(true),
            json!(-1),
            json!(0),
            json!(0.5),
            json!(1.0),
            json!(101),
            json!(256),
            json!(65536),
            json!(4294967296u64),
            json!(1e39),
            json!(""),
            json!("x"),
            json!("none"),
            json!("auto"),
            json!("1fr"),
            json!("50%"),
            json!("-.5%"),
            json!("5.%"),
            json!("1e1%"),
            json!("inf%"),
            json!(" 1%"),
            json!([]),
            json!([0]),
            json!([0, 0]),
            json!([0, 0, 0, 0, 0]),
            json!([value]),
            json!([value, value]),
            json!({}),
            json!({ "x": 0 }),
            json!({ "type": "row" }),
        ];

        match value {
            Value::String(text) => {
                variations.push(json!(text.to_uppercase()));
                variations.push(json!(format!("{text} ")));
                variations.push(json!({ text: null }));
                variations.push(json!({ text: value }));
            }

            Value::Array(values) => {
                for idx in 0..values.len() {
                    let mut fewer = values.clone();
                    fewer.remove(idx);
                    variations.push(fewer.into());
                }

                variations.push(values.iter().rev().cloned().collect());
            }

            Value::Object(entries) => {
                for key in entries.keys() {
                    let mut fewer = entries.clone();
                    fewer.remove(key);
                    variations.push(fewer.into());
                }

                let mut more = entries.clone();
                more.insert("x".to_string(), Value::Null);
                variations.push(more.into());
                variations.push(entries.values().cloned().collect());
            }

            _ => {}
        }

        variations
    }
}
