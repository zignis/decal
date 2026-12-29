//! `properties!` macro test.

#[macro_use]
mod object;
mod filters;
mod nodes;
mod paints;
mod source;

use crate::{
    case,
    schema,
};
use object::{
    Entry,
    Object,
    Sample,
    read,
};
use serde_json::{
    Map,
    Value,
    json,
};
use source::{
    Key,
    Table,
    tables,
};
use std::collections::BTreeSet;

fn objects() -> Vec<Object> {
    [nodes::objects(), paints::objects(), filters::objects()]
        .into_iter()
        .flatten()
        .collect()
}

/// The failures of a test.
#[derive(Default)]
struct Failures(Vec<String>);

impl Failures {
    /// Checks that a text is a scene that is written as `expected`.
    fn expect_scene(&mut self, text: &str, expected: &Value) {
        let scene = match read(text) {
            Ok(scene) => scene,
            Err(error) => {
                self.0.push(format!("{text} is an error: {error}"));
                return;
            }
        };

        let written = case::write(&scene);

        if written != *expected {
            self.0
                .push(format!("{text} is written as {written}, not as {expected}"));
        }

        let read_again = read(&written.to_string());

        if read_again.as_ref() != Ok(&scene) {
            self.0
                .push(format!("{written} is not the same scene as {text}"));
        }
    }

    /// Checks that a text has an error.
    fn expect_error(&mut self, text: &str, expected: &str) {
        let error = match read(text) {
            Ok(_) => "no error".to_string(),
            Err(error) => error,
        };

        if error != expected {
            self.0
                .push(format!("{text}: the error is `{error}`, not `{expected}`"));
        }
    }

    /// Checks that the schema and the reader agree on a text.
    fn expect_same_schema(&mut self, text: &str) {
        self.0
            .extend(schema::compare(&serde_json::from_str(text).unwrap()).err());
    }

    fn check(self) {
        assert!(
            self.0.is_empty(),
            "{} failures\n{}\n",
            self.0.len(),
            self.0.join("\n")
        );
    }
}

/// Returns the key of a sample in the tables of its object.
fn find_key<'a>(tables: &'a [Table], object: &Object, sample: &Sample) -> &'a Key {
    tables
        .iter()
        .filter(|table| object.types.contains(&table.name.as_str()))
        .flat_map(|table| &table.keys)
        .find(|key| key.name == sample.key)
        .unwrap_or_else(|| panic!("{:?} have no key `{}`", object.types, sample.key))
}

fn is_required(tables: &[Table], object: &Object, sample: &Sample) -> bool {
    // text and path are different nodes with the same options
    let is_in_base = object.base.get(sample.key).is_some();
    let is_required = tables.iter().any(|table| {
        object.types.contains(&table.name.as_str())
            && table.required.iter().any(|key| key == sample.key)
    });

    assert_eq!(is_in_base, is_required, "`{}`", sample.key);
    is_required
}

/// Returns the pairs of samples of an object with their keys.
fn pairs<'a>(tables: &'a [Table], object: &'a Object) -> Vec<[(&'a Sample, &'a Key); 2]> {
    let mut pairs = Vec::new();

    for (idx, first) in object.samples.iter().enumerate() {
        for second in &object.samples[idx + 1..] {
            pairs.push([
                (first, find_key(tables, object, first)),
                (second, find_key(tables, object, second)),
            ]);
        }
    }

    pairs
}

#[test]
fn every_key_of_every_type_has_a_sample() {
    let objects = objects();
    let tables = tables();
    let mut names = BTreeSet::new();

    for table in &tables {
        assert!(names.insert(&table.name), "`{}` is not unique", table.name);

        let objects: Vec<_> = objects
            .iter()
            .filter(|object| object.types.contains(&table.name.as_str()))
            .collect();
        assert!(!objects.is_empty(), "`{}` is not tested", table.name);

        for key in &table.keys {
            assert!(
                objects
                    .iter()
                    .any(|object| object.sample(&key.name).is_some()),
                "`{}` has no sample for `{}`",
                table.name,
                key.name
            );
        }
    }

    for object in &objects {
        for name in object.types {
            assert!(names.contains(&name.to_string()), "unknown type `{name}`");
        }

        for sample in &object.samples {
            find_key(&tables, object, sample);
        }
    }
}

#[test]
fn values_are_written_as_they_are_read() {
    let mut failures = Failures::default();

    for object in objects() {
        if object.is_base_valid {
            for text in object.texts(&[]) {
                failures.expect_scene(&text, &object.written(&Map::new()));
                failures.expect_same_schema(&text);
            }
        }

        for sample in &object.samples {
            for text in object.texts(&[(sample.key, &sample.value)]) {
                failures.expect_scene(&text, &object.written(&sample.written));
                failures.expect_same_schema(&text);
            }
        }
    }

    failures.check();
}

#[test]
fn only_output_keys_are_written() {
    let tables = tables();

    for object in objects() {
        for sample in &object.samples {
            let key = find_key(&tables, &object, sample);

            // these are written by the type of the object
            let is_special = object
                .types
                .iter()
                .any(|name| matches!(*name, "NodeOptions" | "ColorMatrix" | "Effect"));

            if key.is_input && is_special {
                continue;
            }

            assert_eq!(
                sample.written.contains_key(sample.key),
                !key.is_input,
                "`{}` of {:?}",
                sample.key,
                object.types
            );
        }
    }
}

#[test]
fn defaults_are_left_out_unless_the_key_is_required() {
    let tables = tables();
    let mut failures = Failures::default();

    for object in objects() {
        for sample in &object.samples {
            if sample.default.is_null() {
                continue;
            }

            let mut written = Map::new();

            if is_required(&tables, &object, sample) {
                written.insert(sample.key.to_string(), sample.default.clone());
            }

            for text in object.texts(&[(sample.key, &sample.default)]) {
                failures.expect_scene(&text, &object.written(&written));
            }
        }
    }

    failures.check();
}

#[test]
fn null_is_the_same_as_no_key() {
    let tables = tables();
    let mut failures = Failures::default();

    for object in objects() {
        for sample in &object.samples {
            let prefix = object.error_in(sample.key, "invalid type: null, expected ");
            for text in &object.texts(&[(sample.key, &Value::Null)]) {
                if is_required(&tables, &object, sample) {
                    let error = read(text).err().unwrap_or_default();

                    if !error.starts_with(&prefix) {
                        failures.0.push(format!(
                            "{text}: the error is `{error}`, it does not start with `{prefix}`"
                        ));
                    }
                } else if !object.is_base_valid {
                    failures.expect_error(text, &object.error(filters::NO_EFFECT));
                } else {
                    failures.expect_scene(text, &object.written(&Map::new()));
                }

                failures.expect_same_schema(text);
            }
        }
    }

    failures.check();
}

#[test]
fn required_keys_cannot_be_missing() {
    let tables = tables();
    let mut failures = Failures::default();

    for object in objects() {
        for sample in &object.samples {
            if !is_required(&tables, &object, sample) {
                continue;
            }

            let base: Vec<Entry> = object
                .base
                .as_object()
                .unwrap()
                .iter()
                .map(|(key, value)| (key.as_str(), value))
                .filter(|(key, _)| *key != sample.key)
                .collect();
            let text = object.text(&base);
            let error = format!("missing field `{}`", sample.key);
            failures.expect_error(&text, &object.error(&error));
            failures.expect_same_schema(&text);
        }
    }

    failures.check();
}

#[test]
fn invalid_values_are_errors() {
    let mut failures = Failures::default();

    for object in objects() {
        for sample in &object.samples {
            let error = object.error_in(sample.key, sample.error);

            for text in &object.texts(&[(sample.key, &sample.invalid)]) {
                failures.expect_error(text, &error);
                failures.expect_same_schema(text);
            }
        }
    }

    failures.check();
}

#[test]
fn shorthands_have_a_value_for_each_field_at_most() {
    let tables = tables();
    let mut failures = Failures::default();

    for object in objects() {
        for sample in &object.samples {
            let key = find_key(&tables, &object, sample);
            let max = key.fields.len();

            if max == 1 || key.is_converted {
                continue;
            }

            let item = match &sample.value {
                Value::Array(items) => items[0].clone(),
                value => value.clone(),
            };

            for len in 0..=max + 1 {
                let list = json!(vec![&item; len]);
                let error = format!("expected 1 to {max} values, found {len}");
                let error = object.error_in(sample.key, &error);

                for text in &object.texts(&[(sample.key, &list)]) {
                    if (1..=max).contains(&len) {
                        // same values can be written as a single one
                        let [expected, _] = object.texts(&[(sample.key, &item)]);
                        failures.expect_scene(text, &case::write(&read(&expected).unwrap()));
                    } else {
                        failures.expect_error(text, &error);
                    }

                    failures.expect_same_schema(text);
                }
            }
        }
    }

    failures.check();
}

#[test]
fn keys_cannot_be_repeated() {
    let mut failures = Failures::default();

    for object in objects() {
        for sample in &object.samples {
            let error = object.error(&format!("duplicate field `{}`", sample.key));

            for [first, second] in [
                [&sample.value, &sample.value],
                [&sample.value, &Value::Null],
                [&Value::Null, &sample.value],
            ] {
                for text in object.texts(&[(sample.key, first), (sample.key, second)]) {
                    // a req key is an error before it is repeated
                    if text.contains(&format!("{:?}:null", sample.key))
                        && object.base.get(sample.key).is_some()
                    {
                        assert!(read(&text).is_err(), "{text}");
                    } else {
                        failures.expect_error(&text, &error);
                    }
                }
            }
        }
    }

    failures.check();
}

#[test]
fn keys_are_exact() {
    let mut failures = Failures::default();

    for object in objects() {
        for sample in &object.samples {
            for key in [
                sample.key.to_uppercase(),
                format!("{} ", sample.key),
                format!("{}_", sample.key),
                format!("{}\0", sample.key),
                sample.key.replace('_', "-") + "-",
            ] {
                let texts = object.texts(&[(key.as_str(), &sample.value)]);

                for (text, name) in texts.iter().zip(object.names) {
                    let error = object.error(&format!("`{name}` has no property `{key}`"));
                    failures.expect_error(text, &error);
                    failures.expect_same_schema(text);
                }
            }
        }
    }

    failures.check();
}

#[test]
fn keys_with_the_same_fields_cannot_be_in_the_same_object() {
    let tables = tables();
    let mut failures = Failures::default();
    let mut count = 0;

    for object in objects() {
        for [(first, first_key), (second, second_key)] in pairs(&tables, &object) {
            if !is_conflict(first_key, second_key) {
                continue;
            }

            count += 1;

            for [a, b] in [[first, second], [second, first]] {
                let error = object.error(&format!(
                    "`{}` and `{}` cannot be in the same object",
                    a.key, b.key
                ));

                for text in object.texts(&[(a.key, &a.value), (b.key, &b.value)]) {
                    failures.expect_error(&text, &error);
                    failures.expect_same_schema(&text);
                }
            }

            // a key without a value has no fields
            let entries = [(first.key, &first.value), (second.key, &Value::Null)];

            for text in object.texts(&entries) {
                failures.expect_scene(&text, &object.written(&first.written));
                failures.expect_same_schema(&text);
            }
        }
    }

    assert!(count > 0);
    failures.check();
}

fn shares_field(first: &Key, second: &Key) -> bool {
    first
        .fields
        .iter()
        .any(|field| second.fields.contains(field))
}

fn is_conflict(first: &Key, second: &Key) -> bool {
    shares_field(first, second) && first.fields.len() == second.fields.len()
}

#[test]
fn order_of_keys_has_no_meaning() {
    let tables = tables();
    let mut failures = Failures::default();

    for object in objects() {
        for [(first, first_key), (second, second_key)] in pairs(&tables, &object) {
            if is_conflict(first_key, second_key) {
                continue;
            }

            let entries = [(first.key, &first.value), (second.key, &second.value)];
            let mut texts = object.texts(&entries).to_vec();
            texts.extend(object.texts(&[entries[1], entries[0]]));

            let is_separate = first
                .written
                .keys()
                .all(|key| !second.written.contains_key(key));

            let expected = if is_separate {
                let mut written = first.written.clone();
                written.extend(second.written.clone());
                object.written(&written)
            } else {
                case::write(&read(&texts[0]).unwrap())
            };

            for text in &texts {
                failures.expect_scene(text, &expected);
            }
        }
    }

    failures.check();
}

#[test]
fn narrow_keys_win_over_wide_keys() {
    let tables = tables();
    let mut count = 0;

    for object in objects() {
        for [first, second] in pairs(&tables, &object) {
            let ((wide, wide_key), (narrow, narrow_key)) =
                if first.1.fields.len() > second.1.fields.len() {
                    (first, second)
                } else {
                    (second, first)
                };

            if !shares_field(wide_key, narrow_key) || is_conflict(wide_key, narrow_key) {
                continue;
            }

            count += 1;

            // a narrow value can equal a part of the wide one
            let is_changed = [&wide.value, &wide.default].into_iter().any(|value| {
                let [wide_only, _] = object.texts(&[(wide.key, value)]);
                let [first, _] = object.texts(&[(wide.key, value), (narrow.key, &narrow.value)]);
                let [second, _] = object.texts(&[(narrow.key, &narrow.value), (wide.key, value)]);
                assert_eq!(read(&first), read(&second), "{first}");
                read(&first) != read(&wide_only)
            });

            assert!(is_changed, "`{}` has no effect", narrow.key);
        }
    }

    assert!(count > 0);
}
