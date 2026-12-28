use super::Filter;
use crate::{
    filters::{
        Effect,
        FilterRegion,
        Preset,
        primitives::PrimitivesRef,
        write_preset,
    },
    json::{
        FromJson,
        Key,
        Keys,
        List,
        Properties,
        impl_deserialize,
        schema::impl_schema,
    },
};
use serde::{
    Deserialize,
    Deserializer,
    Serialize,
    Serializer,
    de::{
        Error,
        MapAccess,
    },
    ser::SerializeMap,
};

const PRIMITIVES: &str = "primitives";

/// A chain of presets is written as a list. Other filters are written as their
/// primitives.
impl Serialize for Filter {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut parts = Vec::new();

        for &preset in &self.presets {
            parts.push(FilterRef {
                preset: Some(preset),
                filter: None,
            });
        }

        // last filter of a chain sets region and units
        match parts.last_mut() {
            Some(last) => last.filter = Some(self),
            None => parts.push(FilterRef {
                preset: None,
                filter: Some(self),
            }),
        }

        List(parts).serialize(serializer)
    }
}

/// A preset of a chain or a filter.
struct FilterRef<'a> {
    preset: Option<Preset>,
    /// The filter with the region and the units.
    filter: Option<&'a Filter>,
}

impl Serialize for FilterRef<'_> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut object = serializer.serialize_map(None)?;

        if let Some(preset) = self.preset {
            write_preset(preset, &mut object)?;
        } else if let Some(filter) = self.filter {
            object.serialize_entry(PRIMITIVES, &PrimitivesRef(&filter.primitives))?;
        }

        if let Some(filter) = self.filter {
            filter.write(&Filter::default(), &mut object)?;
            filter.region.write(&FilterRegion::default(), &mut object)?;
        }

        object.end()
    }
}

/// Reads a filter or a list of filters applied in order.
impl<'de> Deserialize<'de> for Filter {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let List(filters) = List::deserialize(deserializer)?;
        let filters: Vec<Self> = filters.into_iter().map(|Single(filter)| filter).collect();
        Ok(filters.into())
    }
}

impl_schema!(inline [] Filter, |generator| {
    generator.subschema_for::<List<Single>>()
});

/// A filter that is not a list.
struct Single(Filter);

impl_deserialize!([] Single);

impl FromJson for Single {
    const EXPECTED: &'static str = r#"a filter object like { "blur": 4 }"#;

    fn from_object<'de, A>(mut object: A) -> Result<Self, A::Error>
    where
        A: MapAccess<'de>,
    {
        let mut effect = Effect::default();
        let mut filter = Filter::default();
        let mut keys = Keys::default();

        while let Some(Key(key)) = object.next_key()? {
            if !effect.read(&key, &mut object, &mut keys)?
                && !filter.read(&key, &mut object, &mut keys)?
                && !filter.region.read(&key, &mut object, &mut keys)?
            {
                return Err(keys.unknown("filter", &key));
            }
        }

        let effect = effect
            .filter
            .ok_or_else(|| A::Error::custom("expected a preset like `blur` or `primitives`"))?;

        Ok(Self(Filter {
            primitives: effect.primitives,
            presets: effect.presets,
            ..filter
        }))
    }
}

impl_schema!("Filter" [] Single, |generator| {
    let mut object = ObjectSchema::new(generator);
    Effect::default().schema(&mut object);
    object.require_one();
    Filter::default().schema(&mut object);
    FilterRegion::default().schema(&mut object);
    object.finish("Filter")
});
