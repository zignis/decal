use crate::case::without_null;
use decal::prelude::Scene;
use serde_json::{
    Map,
    Value,
};

/// A property with its values.
pub struct Sample {
    pub key: &'static str,
    /// A value that differs from the default.
    pub value: Value,
    /// The entries that are written for the value.
    pub written: Map<String, Value>,
    /// The default or `null` if it has no other value.
    pub default: Value,
    pub invalid: Value,
    /// The error for the invalid value.
    pub error: &'static str,
}

/// An object in a scene.
pub struct Object {
    /// The types with the properties of the object.
    pub types: &'static [&'static str],
    /// The names in errors if the type is the first and the last key.
    pub names: [&'static str; 2],
    /// The scene with `$` in the place of the object.
    pub scene: &'static str,
    /// The path of the object in errors.
    pub path: &'static str,
    /// The entries that the object always needs.
    pub base: Value,
    /// Whether the base is valid without another key.
    pub is_base_valid: bool,
    /// The key whose value is written instead of an object that has no other.
    pub short_key: Option<&'static str>,
    pub samples: Vec<Sample>,
}

/// Creates the samples of an object.
macro_rules! samples {
    ($($key:literal: $value:tt $(=> $written:tt)?, default $default:tt, not $invalid:tt: $error:expr;)*) => {
        vec![$({
            #[allow(unused_variables)]
            let written = serde_json::json!({ $key: $value });
            $(let written = serde_json::json!($written);)?

            $crate::properties::object::Sample {
                key: $key,
                value: serde_json::json!($value),
                written: written.as_object().unwrap().clone(),
                default: serde_json::json!($default),
                invalid: serde_json::json!($invalid),
                error: $error,
            }
        }),*]
    };
}

pub type Entry<'a> = (&'a str, &'a Value);

impl Object {
    /// Returns the texts of scenes whose object has the given entries.
    pub fn texts(&self, entries: &[Entry]) -> [String; 2] {
        let mut base: Vec<Entry> = Vec::new();

        for (key, value) in self.base.as_object().unwrap() {
            if entries.iter().all(|(name, _)| name != key) {
                base.push((key, value));
            }
        }

        [
            self.text(&[&base, entries].concat()),
            self.text(&[entries, &base].concat()),
        ]
    }

    /// Returns the text of a scene whose object has exactly the given entries.
    pub fn text(&self, entries: &[Entry]) -> String {
        let entries: Vec<_> = entries
            .iter()
            .map(|(key, value)| format!("{}:{value}", Value::from(*key)))
            .collect();
        let object = format!("{{{}}}", entries.join(","));
        self.scene.replace('$', &object)
    }

    /// Returns the scene that is written for an object with the given entries.
    pub fn written(&self, entries: &Map<String, Value>) -> Value {
        let mut object = self.base.clone();

        for (key, value) in entries {
            object[key] = value.clone();
        }

        if let Some(short_key) = self.short_key {
            let is_short = object
                .as_object()
                .unwrap()
                .keys()
                .all(|key| key == short_key || key == "type");

            if is_short {
                object = object[short_key].clone();
            }
        }

        // an empty value is left out
        let text = self.scene.replace('$', &object.to_string());
        without_null(serde_json::from_str(&text).unwrap())
    }

    /// Returns the message of an error of the object.
    pub fn error(&self, message: &str) -> String {
        if self.path.is_empty() {
            message.to_string()
        } else {
            format!("{}: {message}", self.path)
        }
    }

    /// Returns the error in the value of a key.
    pub fn error_in(&self, key: &str, message: &str) -> String {
        let in_key = join_key(key, message);
        if self.path.is_empty() {
            in_key
        } else {
            format!("{}.{in_key}", self.path)
        }
    }

    pub fn sample(&self, key: &str) -> Option<&Sample> {
        self.samples.iter().find(|sample| sample.key == key)
    }
}

fn join_key(key: &str, message: &str) -> String {
    // paths of errors in lists and objects continue the key
    if message.starts_with(['[', '.']) {
        format!("{key}{message}")
    } else {
        format!("{key}: {message}")
    }
}

/// Reads a scene. The error has no position.
pub fn read(text: &str) -> Result<Scene, String> {
    serde_json::from_str(text).map_err(|error| {
        let error = error.to_string();
        let (message, _) = error.split_once(" at line 1 column ").unwrap();
        message.to_string()
    })
}
