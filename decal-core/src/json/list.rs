use super::{
    FromJson,
    Strict,
    expected,
    impl_deserialize,
    schema::impl_schema,
};
use serde::{
    Deserialize,
    Deserializer,
    Serialize,
    Serializer,
    de::{
        DeserializeOwned,
        Error,
        IgnoredAny,
        IntoDeserializer,
        MapAccess,
        SeqAccess,
        Visitor,
        value::MapAccessDeserializer,
    },
};
use smallvec::SmallVec;
use std::{
    fmt::Formatter,
    marker::PhantomData,
};

/// Writes a list of values. A list with one value is just the value.
pub(crate) fn write_list<S, T>(values: &[T], serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
    T: Serialize,
{
    match values {
        [value] => value.serialize(serializer),
        values => values.serialize(serializer),
    }
}

/// Reads a list of values or a single value.
pub(crate) fn read_list<'de, D, C>(deserializer: D) -> Result<C, D::Error>
where
    D: Deserializer<'de>,
    C: Default + IntoIterator + Extend<C::Item>,
    C::Item: Deserialize<'de>,
{
    deserializer.deserialize_any(ListVisitor(PhantomData))
}

/// Reads a list with 1 to `N` values or a single value.
pub(crate) fn read_values<'de, D, T, const N: usize>(
    deserializer: D,
) -> Result<SmallVec<[T; N]>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    let values: SmallVec<[T; N]> = read_list(deserializer)?;

    if values.is_empty() || values.len() > N {
        return Err(expected(format_args!("1 to {N} values"), values.len()));
    }

    Ok(values)
}

struct ListVisitor<C>(PhantomData<C>);

impl<C> ListVisitor<C>
where
    C: Default + IntoIterator + Extend<C::Item>,
{
    fn single<'de, D>(deserializer: D) -> Result<C, D::Error>
    where
        D: Deserializer<'de>,
        C::Item: Deserialize<'de>,
    {
        let mut values = C::default();
        let Strict(value) = Strict::deserialize(deserializer)?;
        values.extend([value]);
        Ok(values)
    }
}

/// Implements the methods for a single value.
macro_rules! visit_single {
    ($($method:ident: $value:ty,)*) => {$(
        fn $method<E>(self, value: $value) -> Result<C, E>
        where
            E: Error,
        {
            Self::single(value.into_deserializer())
        }
    )*};
}

impl<'de, C> Visitor<'de> for ListVisitor<C>
where
    C: Default + IntoIterator + Extend<C::Item>,
    C::Item: Deserialize<'de>,
{
    type Value = C;

    fn expecting(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("a value or a list")
    }

    fn visit_unit<E>(self) -> Result<C, E>
    where
        E: Error,
    {
        Self::single(().into_deserializer())
    }

    visit_single! {
        visit_bool: bool,
        visit_i64: i64,
        visit_u64: u64,
        visit_f64: f64,
        visit_str: &str,
    }

    fn visit_map<A>(self, object: A) -> Result<C, A::Error>
    where
        A: MapAccess<'de>,
    {
        Self::single(MapAccessDeserializer::new(object))
    }

    fn visit_seq<A>(self, mut list: A) -> Result<C, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let mut values = C::default();

        while let Some(Strict(value)) = list.next_element()? {
            values.extend([value]);
        }

        Ok(values)
    }
}

/// A list of values or a single value.
#[derive(Serialize, Deserialize)]
#[serde(
    transparent,
    bound(serialize = "T: Serialize", deserialize = "T: Deserialize<'de>")
)]
pub(crate) struct List<T>(
    #[serde(serialize_with = "write_list", deserialize_with = "read_list")] pub(crate) Vec<T>,
);

impl_schema!(inline [T: JsonSchema] List<T>, |generator| {
    let value = generator.subschema_for::<T>();
    json_schema!({ "anyOf": [value, { "type": "array", "items": value }] })
});

/// Values in the form of a CSS shorthand that leaves out repeated values at the
/// end.
pub(crate) struct Shorthand<T, const N: usize>(pub(crate) [T; N]);

/// Returns the index of a value in a shorthand with `len` values.
fn shorthand_index(mut idx: usize, len: usize) -> usize {
    // missing sides repeat the opposite side
    while idx >= len {
        idx = idx.saturating_sub(2);
    }

    idx
}

impl<T, const N: usize> Serialize for Shorthand<T, N>
where
    T: Serialize + PartialEq,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let Self(values) = self;
        let mut len = N;

        while len > 1 && values[len - 1] == values[shorthand_index(len - 1, len - 1)] {
            len -= 1;
        }

        write_list(&values[..len], serializer)
    }
}

impl<'de, T, const N: usize> Deserialize<'de> for Shorthand<T, N>
where
    T: Deserialize<'de> + Clone,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let values: SmallVec<[T; N]> = read_values(deserializer)?;
        let value = |idx| values[shorthand_index(idx, values.len())].clone();
        Ok(Self(std::array::from_fn(value)))
    }
}

impl_schema!(inline [T: JsonSchema, const N: usize] Shorthand<T, N>, |generator| {
    let value = generator.subschema_for::<T>();
    json_schema!({
        "anyOf": [
            value,
            { "type": "array", "items": value, "minItems": 1, "maxItems": N },
        ],
    })
});

/// A list with a fixed number of values.
pub(crate) struct Values<T, const N: usize>(pub(crate) [T; N]);

impl<T, const N: usize> Serialize for Values<T, N>
where
    T: Serialize,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.collect_seq(&self.0)
    }
}

impl<'de, T, const N: usize> Deserialize<'de> for Values<T, N>
where
    T: Deserialize<'de>,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let values = Vec::deserialize(deserializer)?;
        values
            .try_into()
            .map(Self)
            .map_err(|values: Vec<T>| expected(format_args!("{N} values"), values.len()))
    }
}

impl_schema!(inline [T: JsonSchema, const N: usize] Values<T, N>, |generator| json_schema!({
    "type": "array",
    "items": generator.subschema_for::<T>(),
    "minItems": N,
    "maxItems": N,
}));

/// A list with two values of different types.
#[derive(Serialize)]
pub(crate) struct Pair<A, B>(pub(crate) A, pub(crate) B);

impl_deserialize!([A: DeserializeOwned, B: DeserializeOwned] Pair<A, B>);

impl<A, B> FromJson for Pair<A, B>
where
    A: DeserializeOwned,
    B: DeserializeOwned,
{
    const EXPECTED: &'static str = "a list with 2 values";

    fn from_list<'de, L>(mut list: L) -> Result<Self, L::Error>
    where
        L: SeqAccess<'de>,
    {
        let first = list.next_element()?;
        let second = list.next_element()?;
        let mut len = usize::from(first.is_some()) + usize::from(second.is_some());

        while list.next_element::<IgnoredAny>()?.is_some() {
            len += 1;
        }

        match (first, second) {
            (Some(Strict(first)), Some(Strict(second))) if len == 2 => Ok(Self(first, second)),
            _ => Err(expected("2 values", len)),
        }
    }
}

/// Reads the two fields of an enum value.
#[cfg(feature = "grid")]
pub(crate) fn read_pair<'de, D, A, B>(deserializer: D) -> Result<(A, B), D::Error>
where
    D: Deserializer<'de>,
    A: DeserializeOwned,
    B: DeserializeOwned,
{
    let Pair(first, second) = Pair::deserialize(deserializer)?;
    Ok((first, second))
}

impl_schema!(inline [A: JsonSchema, B: JsonSchema] Pair<A, B>, |generator| {
    generator.subschema_for::<(A, B)>()
});
