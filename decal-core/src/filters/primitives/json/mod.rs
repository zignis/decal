use crate::{
    filters::filter_primitives::{
        ColorMatrix,
        FilterPrimitive,
        write_matrix,
    },
    json::{
        Key,
        Keys,
        TYPE,
        read_type,
        schema::impl_schema,
    },
    primitives::{
        FilterInput,
        FilterInputInner,
    },
    svg::{
        Iri,
        ResourceIri,
    },
};
use serde::{
    Deserialize,
    Deserializer,
    Serialize,
    Serializer,
    de::{
        DeserializeSeed,
        Error,
        MapAccess,
        SeqAccess,
        Visitor,
    },
    ser::{
        SerializeMap,
        SerializeSeq,
    },
};
use std::fmt::Formatter;
use types::PRIMITIVE_TYPES;

#[cfg(feature = "schemars")]
mod schema;
mod types;

const INPUTS: &str = "inputs";
const MERGE: &str = "merge";
const RESULT: &str = "result";
const SOURCE_ALPHA: &str = "source_alpha";
const SOURCE_GRAPHIC: &str = "source_graphic";

/// Writes the primitives of a filter.
pub(crate) struct PrimitivesRef<'a>(pub(crate) &'a [FilterPrimitive]);

impl Serialize for PrimitivesRef<'_> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut inputs = Vec::new();

        for primitive in self.0 {
            match primitive {
                FilterPrimitive::Merge(merge) => inputs.extend(&merge.inputs),
                _ => inputs.extend(primitive.inputs().iter().filter_map(|(_, input)| *input)),
            }
        }

        let mut results = Vec::new();
        let mut list = serializer.serialize_seq(Some(self.0.len()))?;

        for primitive in self.0 {
            let result = primitive.iri();

            list.serialize_element(&PrimitiveRef {
                primitive,
                results: &results,
                is_used: inputs.contains(&FilterInput::reference(result)),
            })?;

            results.push(result);
        }

        list.end()
    }
}

/// A primitive with the results of the primitives before it.
struct PrimitiveRef<'a> {
    primitive: &'a FilterPrimitive,
    results: &'a [Iri],
    /// Whether a later primitive uses the result.
    is_used: bool,
}

impl PrimitiveRef<'_> {
    /// Returns the name of an input.
    fn input_name<E>(&self, input: FilterInput) -> Result<String, E>
    where
        E: serde::ser::Error,
    {
        match input.0 {
            FilterInputInner::SourceGraphic => Ok(SOURCE_GRAPHIC.to_string()),
            FilterInputInner::SourceAlpha => Ok(SOURCE_ALPHA.to_string()),
            FilterInputInner::Reference(iri) => {
                match self.results.iter().rposition(|&result| result == iri) {
                    Some(idx) => Ok(result_name(idx)),
                    None => Err(E::custom("a filter uses the primitive of another filter")),
                }
            }
        }
    }
}

/// Returns the name for the result of a primitive.
fn result_name(idx: usize) -> String {
    format!("result_{}", idx + 1)
}

impl Serialize for PrimitiveRef<'_> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut object = serializer.serialize_map(None)?;
        object.serialize_entry(TYPE, self.primitive.name())?;

        for (key, input) in self.primitive.inputs() {
            if let Some(input) = input {
                object.serialize_entry(key, &self.input_name::<S::Error>(input)?)?;
            }
        }

        match self.primitive {
            FilterPrimitive::Merge(merge) => {
                let mut names = Vec::new();

                for &input in &merge.inputs {
                    names.push(self.input_name::<S::Error>(input)?);
                }

                object.serialize_entry(INPUTS, &names)?;
            }

            FilterPrimitive::ColorMatrix(ColorMatrix { kind, .. }) => {
                write_matrix(kind, &mut object)?;
            }

            _ => {}
        }

        self.primitive.write(&mut object)?;

        if self.is_used {
            object.serialize_entry(RESULT, &result_name(self.results.len()))?;
        }

        object.end()
    }
}

/// Reads the primitives of a filter.
pub(crate) struct Primitives(pub(crate) Vec<FilterPrimitive>);

impl_schema!(inline [] Primitives, |generator| {
    generator.subschema_for::<Vec<FilterPrimitive>>()
});

impl<'de> Deserialize<'de> for Primitives {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_seq(PrimitivesVisitor)
    }
}

struct PrimitivesVisitor;

impl<'de> Visitor<'de> for PrimitivesVisitor {
    type Value = Primitives;

    fn expecting(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("a list of filter primitives")
    }

    fn visit_seq<A>(self, mut list: A) -> Result<Primitives, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let mut primitives = Vec::new();
        let mut results = Results(Vec::new());

        while let Some((primitive, result)) = list.next_element_seed(PrimitiveSeed(&results))? {
            if let Some(name) = result {
                let input = FilterInput::reference(primitive.iri());
                results.0.push((name, input));
            }

            primitives.push(primitive);
        }

        Ok(Primitives(primitives))
    }
}

/// The named results of the primitives that were read so far.
struct Results(Vec<(String, FilterInput)>);

impl Results {
    /// Returns the input with the given name.
    fn input<E>(&self, name: &str) -> Result<FilterInput, E>
    where
        E: Error,
    {
        match name {
            SOURCE_GRAPHIC => return Ok(FilterInput::source_graphic()),
            SOURCE_ALPHA => return Ok(FilterInput::source_alpha()),
            _ => {}
        }

        // closest result wins
        for (result, input) in self.0.iter().rev() {
            if result == name {
                return Ok(*input);
            }
        }

        Err(E::custom(format_args!(
            "no earlier primitive has the result `{name}`"
        )))
    }

    /// Reads an input of a primitive. Returns `false` if it has none with the
    /// key.
    fn read_input<'de, A>(
        &self,
        primitive: &mut FilterPrimitive,
        key: &str,
        object: &mut A,
        keys: &mut Keys,
    ) -> Result<bool, A::Error>
    where
        A: MapAccess<'de>,
    {
        if let FilterPrimitive::Merge(merge) = primitive
            && key == INPUTS
        {
            keys.add(INPUTS)?;
            let names: Option<Vec<String>> = object.next_value()?;

            for name in names.unwrap_or_default() {
                merge.inputs.push(self.input(&name)?);
            }

            return Ok(true);
        }

        let Some((key, input)) = primitive.input_mut(key) else {
            return Ok(false);
        };

        keys.add(key)?;

        if let Some(name) = object.next_value::<Option<String>>()? {
            *input = Some(self.input(&name)?);
        }

        Ok(true)
    }
}

/// Reads a primitive and the name of its result.
struct PrimitiveSeed<'a>(&'a Results);

impl<'de> DeserializeSeed<'de> for PrimitiveSeed<'_> {
    type Value = (FilterPrimitive, Option<String>);

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for PrimitiveSeed<'_> {
    type Value = (FilterPrimitive, Option<String>);

    fn expecting(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("a filter primitive")
    }

    fn visit_map<A>(self, object: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let Self(results) = self;
        let (name, mut entries, mut keys) = read_type(object)?;
        let mut primitive = FilterPrimitive::from_name(&name)
            .ok_or_else(|| A::Error::unknown_variant(&name, PRIMITIVE_TYPES))?;
        let mut result = None;

        while let Some(Key(key)) = entries.next_key()? {
            if key == RESULT {
                keys.add(RESULT)?;
                result = entries.next_value::<Option<String>>()?;

                if let Some(name @ (SOURCE_GRAPHIC | SOURCE_ALPHA)) = result.as_deref() {
                    return Err(A::Error::custom(format_args!(
                        "`{name}` is already the name of an input"
                    )));
                }
            } else if !results.read_input(&mut primitive, &key, &mut entries, &mut keys)?
                && !primitive.read(&key, &mut entries, &mut keys)?
            {
                return Err(keys.unknown(&name, &key));
            }
        }

        keys.check_required(primitive.required())?;
        Ok((primitive, result))
    }
}
