//! Writes the JSON schema spec of a scene.

use decal::prelude::Scene;
use schemars::{
    Schema,
    generate::SchemaSettings,
    transform::RecursiveTransform,
};
use serde_json::Value;
use std::{
    fs,
    io,
};

mod description;

const PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../decal.schema.json");

/// The tag of a release is its version.
const URL: &str = concat!(
    "https://raw.githubusercontent.com/zignis/decal/",
    env!("CARGO_PKG_VERSION"),
    "/decal.schema.json"
);

fn main() -> io::Result<()> {
    fs::write(PATH, content()?)
}

/// Returns the content of the file.
fn content() -> serde_json::Result<String> {
    let mut json = serde_json::to_string_pretty(&schema())?;
    json.push('\n');
    Ok(json)
}

fn schema() -> Schema {
    let mut schema = SchemaSettings::draft2020_12()
        .with_transform(RecursiveTransform(describe_key))
        .with_transform(RecursiveTransform(clean_description))
        .into_generator()
        .into_root_schema_for::<Scene>();

    schema.insert("$id".to_string(), URL.into());
    schema
}

/// Describes the key of an object.
fn describe_key(schema: &mut Schema) {
    let Some(description) = schema.get("description").cloned() else {
        return;
    };

    if let Some(Value::Object(keys)) = schema.get_mut("properties")
        && keys.len() == 1
    {
        for key in keys.values_mut().filter_map(Value::as_object_mut) {
            key.entry("description").or_insert(description.clone());
        }
    }
}

fn clean_description(schema: &mut Schema) {
    if let Some(Value::String(comment)) = schema.get_mut("description") {
        *comment = description::plain_text(comment);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Map;

    #[test]
    fn file_is_up_to_date() {
        let file = fs::read_to_string(PATH).unwrap_or_default();
        assert!(
            file == content().unwrap(),
            "{PATH} is not up to date, run `just schema`"
        );
    }

    #[test]
    fn all_keys_have_a_description() {
        let mut failures = Vec::new();
        check_descriptions(schema().as_value(), &mut failures);
        assert!(failures.is_empty(), "{failures:#?}");
    }

    fn check_descriptions(schema: &Value, failures: &mut Vec<String>) {
        match schema {
            Value::Array(schemas) => {
                for schema in schemas {
                    check_descriptions(schema, failures);
                }
            }

            Value::Object(schemas) => {
                for (name, schema) in schemas {
                    match schema.as_object() {
                        Some(keys) if name == "properties" => check_keys(keys, failures),
                        _ => check_descriptions(schema, failures),
                    }
                }
            }

            _ => {}
        }
    }

    fn check_keys(keys: &Map<String, Value>, failures: &mut Vec<String>) {
        for (key, schema) in keys {
            // `type` is a constant and `not` a condition for a key described
            // next to it
            let is_known = key == "type" || schema == true || schema.get("not").is_some();

            if !is_known && schema["description"].as_str().is_none_or(str::is_empty) {
                failures.push(format!("{key} in {:?}", keys.keys().collect::<Vec<_>>()));
            }

            check_descriptions(schema, failures);
        }
    }
}
