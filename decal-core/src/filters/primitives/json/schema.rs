use super::{
    INPUTS,
    MERGE,
    RESULT,
    SOURCE_ALPHA,
    SOURCE_GRAPHIC,
};
use crate::{
    filters::{
        FilterRegion,
        filter_primitives::FilterPrimitive,
    },
    json::{
        ObjectSchema,
        Properties,
        schema::impl_schema,
    },
};

/// Returns the schema of the filter primitives with a type.
pub(super) fn primitive_schema<T>(
    title: &str,
    name: &str,
    value: &T,
    generator: &mut schemars::SchemaGenerator,
) -> schemars::Schema
where
    T: Clone + Into<FilterPrimitive> + Properties,
{
    let mut object = ObjectSchema::with_type(name, generator);
    let primitive: FilterPrimitive = value.clone().into();

    for (input, _) in primitive.inputs() {
        object.add::<InputName>(
            input,
            "The `result` of an earlier primitive, `source_graphic` or `source_alpha`. \
            Defaults to the primitive before this one.",
            false,
        );
    }

    if name == MERGE {
        object.add::<Vec<InputName>>(INPUTS, "The inputs from bottom to top.", false);
    }

    object.add::<ResultName>(
        RESULT,
        "A name for the result which later primitives can use as their input.",
        false,
    );

    value.schema(&mut object);
    FilterRegion::default().schema(&mut object);
    object.finish(title)
}

/// The name of an input of a filter primitive.
struct InputName;

impl_schema!(inline [] InputName, |_| json_schema!({
    "type": "string",
    "examples": [SOURCE_GRAPHIC, SOURCE_ALPHA],
}));

/// The name for the result of a filter primitive.
struct ResultName;

impl_schema!(inline [] ResultName, |_| json_schema!({
    "type": "string",
    "not": { "enum": [SOURCE_GRAPHIC, SOURCE_ALPHA] },
}));
