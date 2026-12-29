mod filters;
#[cfg(feature = "grid")]
mod grid;
mod keys;
mod nodes;
mod numbers;
mod paints;
mod syntax;
mod transforms;
mod values;

#[cfg(feature = "schemars")]
use crate::schema;
use decal::prelude::Scene;

/// Returns the error of a scene.
fn error(json: &str) -> String {
    match serde_json::from_str::<Scene>(json) {
        Ok(_) => panic!("expected an error for {json}"),
        Err(error) => error.to_string(),
    }
}

/// Checks the errors for the properties of a node.
fn check_errors(node_type: &str, cases: &[(&str, &str)]) {
    let mut failures = Vec::new();

    for (properties, expected) in cases {
        let json = format!(r#"{{ "type": "{node_type}", {properties} }}"#);
        let error = error(&json);
        let (message, _) = error.split_once(" at line 1 column ").unwrap();

        if message != *expected {
            failures.push(format!(
                "{properties}: the error is `{message}`, not `{expected}`"
            ));
        }

        #[cfg(feature = "schemars")]
        failures.extend(schema::compare(&serde_json::from_str(&json).unwrap()).err());
    }

    assert!(failures.is_empty(), "\n{}\n", failures.join("\n"));
}
