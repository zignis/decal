use crate::json::{
    Properties,
    SetField,
    TYPE,
};
use schemars::{
    JsonSchema,
    Schema,
    SchemaGenerator,
    json_schema,
};
use serde_json::{
    Map,
    Value,
    json,
};

/// The schema of an object.
pub(crate) struct ObjectSchema<'a> {
    generator: &'a mut SchemaGenerator,
    properties: Map<String, Value>,
    required: Vec<&'static str>,
    fields: Vec<SetField>,
    /// Keys of which exactly one is required.
    alternatives: Vec<&'static str>,
}

impl<'a> ObjectSchema<'a> {
    pub(crate) fn new(generator: &'a mut SchemaGenerator) -> Self {
        Self {
            generator,
            properties: Map::new(),
            required: Vec::new(),
            fields: Vec::new(),
            alternatives: Vec::new(),
        }
    }

    /// Creates the schema of an object with a type.
    pub(crate) fn with_type(name: &str, generator: &'a mut SchemaGenerator) -> Self {
        let mut object = Self::new(generator);
        object.insert(TYPE, json!({ "const": name }));
        object.required.push(TYPE);
        object
    }

    /// Adds a key with the schema of its value.
    pub(crate) fn insert(&mut self, key: &'static str, schema: Value) {
        self.properties.insert(key.to_string(), schema);
    }

    /// Adds a key with a value of the type `J`.
    pub(crate) fn add<J>(&mut self, key: &'static str, description: &str, is_required: bool)
    where
        J: JsonSchema,
    {
        let mut schema = if is_required {
            self.required.push(key);
            self.generator.subschema_for::<J>()
        } else {
            // `null` is the same as no key
            self.generator.subschema_for::<Option<J>>()
        };

        schema.insert("description".to_string(), description.trim_start().into());
        self.insert(key, schema.to_value());
    }

    /// Adds a key with the fields that it sets.
    pub(crate) fn property<J, T, const N: usize>(
        &mut self,
        key: &'static str,
        description: &str,
        required: &[&str],
        fields: [(&'static str, &T); N],
        _convert: impl FnOnce(J) -> [T; N], // only here for its type
    ) where
        J: JsonSchema,
    {
        self.add::<J>(key, description, required.contains(&key));

        for (name, _) in fields {
            self.fields.push(SetField {
                name,
                key,
                reach: N,
            });
        }
    }

    /// Removes the keys for which `is_kept` returns `false`.
    pub(crate) fn retain(&mut self, is_kept: impl Fn(&str) -> bool) {
        self.properties.retain(|key, _| is_kept(key));
        self.required.retain(|key| is_kept(key));
        self.fields.retain(|field| is_kept(field.key));
    }

    /// Requires exactly one of the keys that were added so far.
    pub(crate) fn require_one(&mut self) {
        self.alternatives = self.fields.drain(..).map(|field| field.key).collect();
    }

    /// Returns the pairs of keys that cannot be in the same object.
    fn conflicts(&self) -> Vec<Value> {
        let mut conflicts = Vec::new();

        for (idx, field) in self.fields.iter().enumerate() {
            for other in &self.fields[..idx] {
                let conflict = with_values(&[other.key, field.key]);
                if field.conflicts_with(other) && !conflicts.contains(&conflict) {
                    conflicts.push(conflict);
                }
            }
        }

        conflicts
    }

    pub(crate) fn finish(self, title: &str) -> Schema {
        let conflicts = self.conflicts();
        let mut schema = json_schema!({
            "title": title,
            "type": "object",
            "properties": self.properties,
            "additionalProperties": false,
        });

        if !self.required.is_empty() {
            schema.insert("required".to_string(), json!(self.required));
        }

        if !conflicts.is_empty() {
            schema.insert("not".to_string(), json!({ "anyOf": conflicts }));
        }

        if !self.alternatives.is_empty() {
            let alternatives = self.alternatives.iter().map(|&key| with_values(&[key]));
            schema.insert("oneOf".to_string(), alternatives.collect());
        }

        schema
    }
}

/// Returns the schema of an object that has a value for each of the keys.
fn with_values(keys: &[&str]) -> Value {
    let mut properties = Map::new();

    for key in keys {
        properties.insert(key.to_string(), json!({ "not": { "type": "null" } }));
    }

    json!({ "required": keys, "properties": properties })
}

/// Returns the schema of an object with the properties of a value.
pub(crate) fn object_schema<T>(title: &str, value: &T, generator: &mut SchemaGenerator) -> Schema
where
    T: Properties,
{
    let mut object = ObjectSchema::new(generator);
    value.schema(&mut object);
    object.finish(title)
}

/// Returns the schema of an object with a type and the properties of a value.
pub(crate) fn typed_object_schema<T>(
    title: &str,
    name: &str,
    value: &T,
    generator: &mut SchemaGenerator,
) -> Schema
where
    T: Properties,
{
    let mut object = ObjectSchema::with_type(name, generator);
    value.schema(&mut object);
    object.finish(title)
}

/// Returns the schema of a string with a decimal number and a unit.
pub(crate) fn unit_schema(unit: &str) -> Schema {
    json_schema!({
        "type": "string",
        "pattern": format!(r"^[+-]?(\d+(\.\d*)?|\.\d+){unit}$"),
    })
}
