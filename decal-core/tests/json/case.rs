#[cfg(feature = "schemars")]
use crate::schema;
use decal::prelude::*;
use serde_json::Value;

/// A method or value of the public API and its form in JSON.
pub struct Case {
    /// The name of the method or value.
    pub item: &'static str,
    /// The code that uses it.
    pub code: &'static str,
    pub scene: Scene,
    /// The JSON as public API (from end-users).
    pub input: Value,
    /// The JSON that is written for the scene.
    pub output: Value,
}

/// Creates a list of cases. The context is a module that creates a scene with a
/// value or with its JSON.
///
/// The output is listed if it differs from the input; `null` if the value is
/// left out.
macro_rules! cases {
    ($context:ident { $($item:path: $code:expr, $input:tt $(=> $output:tt)?;)* }) => {
        vec![$({
            let input = serde_json::json!($input);
            #[allow(unused_variables)]
            let output = input.clone();
            $(let output = serde_json::json!($output);)?

            $crate::case::Case {
                item: stringify!($item),
                code: stringify!($code),
                scene: $context::scene($code),
                input: $context::json(input),
                output: $crate::case::without_null($context::json(output)),
            }
        }),*]
    };
}

/// Returns the JSON without the keys that are `null`.
pub fn without_null(json: Value) -> Value {
    match json {
        Value::Array(values) => values.into_iter().map(without_null).collect(),
        Value::Object(object) => object
            .into_iter()
            .filter(|(_, value)| !value.is_null())
            .map(|(key, value)| (key, without_null(value)))
            .collect(),
        value => value,
    }
}

/// Checks that the JSON of every case is the same scene as its code in both
/// directions.
pub fn check(cases: Vec<Case>) {
    let mut failures = Vec::new();

    for case in cases {
        for failure in case.failures() {
            failures.push(format!("{} ({}): {failure}", case.item, case.code));
        }
    }

    assert!(failures.is_empty(), "\n{}\n", failures.join("\n"));
}

impl Case {
    fn failures(&self) -> Vec<String> {
        let mut failures = Vec::new();
        let written = write(&self.scene);

        if written != self.output {
            failures.push(format!("is written as {written}, not as {}", self.output));
        }

        for json in [&self.input, &self.output] {
            for text in texts(json) {
                let scene = serde_json::from_str(&text);
                failures.extend(self.compare(&text, scene).err());
            }

            // values are read like the objects of js
            let scene = serde_json::from_value(json.clone());
            failures.extend(self.compare(&format!("the value {json}"), scene).err());

            #[cfg(feature = "schemars")]
            if !schema::is_valid(json) {
                failures.push(format!("{json} is not valid in the schema"));
            }
        }

        failures
    }

    /// Checks that a scene that was read from JSON is the scene of the case.
    fn compare(&self, json: &str, scene: serde_json::Result<Scene>) -> Result<(), String> {
        let scene = scene.map_err(|error| format!("{json} is not valid: {error}"))?;
        compare(&scene, &self.scene).map_err(|difference| format!("{json} {difference}"))
    }
}

/// Returns the JSON of a scene.
pub fn write(scene: &Scene) -> Value {
    let text = serde_json::to_string(scene).unwrap();
    serde_json::from_str(&text).unwrap()
}

/// Checks that two scenes are the same. The error has the JSON of both.
pub fn compare(scene: &Scene, expected: &Scene) -> Result<(), String> {
    if scene == expected {
        Ok(())
    } else {
        Err(format!("is {}, not {}", write(scene), write(expected)))
    }
}

/// Returns the text of JSON with the type of all objects as the first and as
/// the last key. The other keys are in opposite orders.
pub fn texts(json: &Value) -> [String; 2] {
    [text(json, true), text(json, false)]
}

fn text(json: &Value, is_type_first: bool) -> String {
    match json {
        Value::Array(values) => {
            let values: Vec<_> = values
                .iter()
                .map(|value| text(value, is_type_first))
                .collect();
            format!("[{}]", values.join(","))
        }

        Value::Object(object) => {
            let mut entries = Vec::new();
            for (key, value) in object {
                let entry = format!("{key:?}:{}", text(value, is_type_first));
                match (key.as_str(), is_type_first) {
                    ("type", true) => entries.insert(0, entry),
                    ("type", false) | (_, true) => entries.push(entry),
                    // type is still behind all other keys
                    (_, false) => entries.insert(0, entry),
                }
            }
            format!("{{{}}}", entries.join(","))
        }

        value => value.to_string(),
    }
}
