use super::{
    Key,
    Keys,
    TYPE,
    duplicate,
    expected,
    with_path,
};
use serde::{
    Deserialize,
    Deserializer,
    de::{
        DeserializeSeed,
        Error,
        IntoDeserializer,
        MapAccess,
        SeqAccess,
        Visitor,
    },
};
use serde_json::Value;
use serde_path_to_error::{
    Path,
    Segment,
    Track,
};
use std::{
    fmt::Formatter,
    vec::IntoIter,
};

/// Reads the type of an object. Returns it with the other entries and the keys
/// that were read.
pub(crate) fn read_type<'de, A>(mut object: A) -> Result<(String, Entries<A>, Keys), A::Error>
where
    A: MapAccess<'de>,
{
    let mut before = Vec::new();

    while let Some(Key(key)) = object.next_key()? {
        if key == TYPE {
            let name = object.next_value()?;
            let mut keys = Keys::default();
            keys.add(TYPE)?;

            let entries = Entries {
                before: before.into_iter(),
                current: None,
                after: object,
            };

            return Ok((name, entries, keys));
        }

        before.push((key.into_owned(), object.next_value()?));
    }

    Err(A::Error::missing_field(TYPE))
}

/// The entries of an object without its type. Keys in front of the type are
/// kept until it is known.
pub(crate) struct Entries<A> {
    before: IntoIter<(String, Unread)>,
    /// The entry whose value is read next.
    current: Option<(String, Unread)>,
    after: A,
}

impl<'de, A> MapAccess<'de> for Entries<A>
where
    A: MapAccess<'de>,
{
    type Error = A::Error;

    fn next_key_seed<K>(&mut self, seed: K) -> Result<Option<K::Value>, A::Error>
    where
        K: DeserializeSeed<'de>,
    {
        self.current = self.before.next();

        match &self.current {
            Some((key, _)) => seed.deserialize(key.as_str().into_deserializer()).map(Some),
            None => self.after.next_key_seed(seed),
        }
    }

    fn next_value_seed<V>(&mut self, seed: V) -> Result<V::Value, A::Error>
    where
        V: DeserializeSeed<'de>,
    {
        let Some((key, Unread(value))) = self.current.take() else {
            return self.after.next_value_seed(seed);
        };
        let mut track = Track::new();

        seed.deserialize(serde_path_to_error::Deserializer::new(value, &mut track))
            .map_err(|error| with_path(&value_path(&key, &track.path()), error))
    }
}

/// Returns the path of an error in the value of a key. The path starts with a
/// dot because it continues the path of the object.
fn value_path(key: &str, path: &Path) -> String {
    let mut full = format!(".{key}");

    for segment in path {
        if !matches!(segment, Segment::Seq { .. }) {
            full.push('.');
        }

        full.push_str(&segment.to_string());
    }

    full
}

/// A value that is kept until the type of its object is known.
struct Unread(Value);

impl<'de> Deserialize<'de> for Unread {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(UnreadVisitor)
    }
}

struct UnreadVisitor;

impl<'de> Visitor<'de> for UnreadVisitor {
    type Value = Unread;

    fn expecting(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("a value")
    }

    fn visit_unit<E>(self) -> Result<Unread, E> {
        Ok(Unread(Value::Null))
    }

    fn visit_bool<E>(self, value: bool) -> Result<Unread, E> {
        Ok(Unread(value.into()))
    }

    fn visit_i64<E>(self, value: i64) -> Result<Unread, E> {
        Ok(Unread(value.into()))
    }

    fn visit_u64<E>(self, value: u64) -> Result<Unread, E> {
        Ok(Unread(value.into()))
    }

    fn visit_f64<E>(self, value: f64) -> Result<Unread, E>
    where
        E: Error,
    {
        // js has numbers that a `Value` cannot have
        let number =
            serde_json::Number::from_f64(value).ok_or_else(|| expected("a number", value))?;
        Ok(Unread(number.into()))
    }

    fn visit_str<E>(self, value: &str) -> Result<Unread, E> {
        Ok(Unread(value.into()))
    }

    fn visit_seq<A>(self, mut list: A) -> Result<Unread, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let mut values = Vec::new();

        while let Some(Unread(value)) = list.next_element()? {
            values.push(value);
        }

        Ok(Unread(values.into()))
    }

    fn visit_map<A>(self, mut object: A) -> Result<Unread, A::Error>
    where
        A: MapAccess<'de>,
    {
        let mut entries = serde_json::Map::new();

        while let Some(key) = object.next_key::<String>()? {
            if entries.contains_key(&key) {
                return Err(duplicate(&key));
            }

            let Unread(value) = object.next_value()?;
            entries.insert(key, value);
        }

        Ok(Unread(entries.into()))
    }
}
