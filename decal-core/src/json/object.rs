#[cfg(feature = "schemars")]
use super::ObjectSchema;
use super::{
    Key,
    Keys,
};
use serde::{
    Serializer,
    de::MapAccess,
    ser::SerializeMap,
};

/// The key with the type of an object.
pub(crate) const TYPE: &str = "type";

/// Reads and writes the properties of an object.
pub(crate) trait Properties {
    /// The keys without a default.
    const REQUIRED: &'static [&'static str];

    /// Reads the value of a key. Returns `false` if the object does not have
    /// it.
    fn read<'de, A>(
        &mut self,
        key: &str,
        object: &mut A,
        keys: &mut Keys,
    ) -> Result<bool, A::Error>
    where
        A: MapAccess<'de>;

    /// Writes the required properties and those that differ from `default`.
    fn write<M>(&self, default: &Self, object: &mut M) -> Result<(), M::Error>
    where
        M: SerializeMap;

    /// Adds the properties to the schema of an object.
    #[cfg(feature = "schemars")]
    fn schema(&self, object: &mut ObjectSchema);
}

/// Reads the properties of an object into `value`.
///
/// `name` is the name of the object in errors and `keys` are the keys already
/// read.
pub(crate) fn read_object<'de, A, T>(
    name: &str,
    mut value: T,
    mut object: A,
    mut keys: Keys,
) -> Result<T, A::Error>
where
    A: MapAccess<'de>,
    T: Properties,
{
    while let Some(Key(key)) = object.next_key()? {
        if !value.read(&key, &mut object, &mut keys)? {
            return Err(keys.unknown(name, &key));
        }
    }

    keys.check_required(T::REQUIRED)?;
    Ok(value)
}

/// Writes an object with the properties that differ from `default`.
pub(crate) fn write_object<S, T>(value: &T, default: &T, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
    T: Properties,
{
    let mut object = serializer.serialize_map(None)?;
    value.write(default, &mut object)?;
    object.end()
}

/// Writes an object with a type.
pub(crate) fn write_typed_object<S, T>(
    name: &str,
    value: &T,
    serializer: S,
) -> Result<S::Ok, S::Error>
where
    S: Serializer,
    T: Properties + Default,
{
    let mut object = serializer.serialize_map(None)?;
    object.serialize_entry(TYPE, name)?;
    value.write(&T::default(), &mut object)?;
    object.end()
}
