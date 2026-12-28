use serde::{
    Deserialize,
    Deserializer,
    de::{
        Error,
        MapAccess,
        SeqAccess,
        Unexpected,
        Visitor,
        value::StrDeserializer,
    },
};
use std::{
    fmt::{
        Display,
        Formatter,
    },
    marker::PhantomData,
};

/// A type that is read from one or more kinds of JSON values.
pub(crate) trait FromJson: Sized {
    /// Describes the valid values in errors.
    const EXPECTED: &'static str;

    /// Returns the value of a finite number or [`None`] if it is not valid.
    fn from_number(_number: f32) -> Option<Self> {
        None
    }

    /// Returns the value of a string or [`None`] if it is not valid.
    fn from_text(_text: &str) -> Option<Self> {
        None
    }

    /// Reads a list.
    fn from_list<'de, A>(_list: A) -> Result<Self, A::Error>
    where
        A: SeqAccess<'de>,
    {
        Err(A::Error::invalid_type(Unexpected::Seq, &Self::EXPECTED))
    }

    /// Reads an object.
    fn from_object<'de, A>(_object: A) -> Result<Self, A::Error>
    where
        A: MapAccess<'de>,
    {
        Err(A::Error::invalid_type(Unexpected::Map, &Self::EXPECTED))
    }
}

/// Reads a value that implements [`FromJson`].
pub(crate) fn read_json<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: FromJson,
{
    deserializer.deserialize_any(JsonVisitor(PhantomData))
}

/// Implements [`Deserialize`] for a type that implements [`FromJson`].
macro_rules! impl_deserialize {
    ([$($generic:tt)*] $ty:ty) => {
        impl<'de, $($generic)*> serde::Deserialize<'de> for $ty {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                $crate::json::read_json(deserializer)
            }
        }
    };
}

pub(crate) use impl_deserialize;

/// Returns the enum value with a name or [`None`] if there is none.
pub(crate) fn from_name<'de, T>(name: &str) -> Option<T>
where
    T: Deserialize<'de>,
{
    T::deserialize(StrDeserializer::<serde::de::value::Error>::new(name)).ok()
}

/// Returns the error for a value that is not valid.
pub(crate) fn expected<T, F, E>(expected: T, found: F) -> E
where
    T: Display,
    F: Display,
    E: Error,
{
    E::custom(format_args!("expected {expected}, found {found}"))
}

/// Returns the error for a key that an object has twice.
pub(crate) fn duplicate<E>(key: &str) -> E
where
    E: Error,
{
    E::custom(format_args!("duplicate field `{key}`"))
}

/// Returns an error with the path of the value in front.
pub(crate) fn with_path<F, E>(path: &str, error: F) -> E
where
    F: Display,
    E: Error,
{
    let message = error.to_string();
    // js errors start with their name
    let message = message.strip_prefix("Error: ").unwrap_or(&message);

    if message.starts_with('.') {
        E::custom(format_args!("{path}{message}"))
    } else {
        E::custom(format_args!("{path}: {message}"))
    }
}

struct JsonVisitor<T>(PhantomData<T>);

impl<T> JsonVisitor<T>
where
    T: FromJson,
{
    /// Reads a number that is `found` in errors.
    fn number<E>(number: f32, found: impl Display) -> Result<T, E>
    where
        E: Error,
    {
        if number.is_finite()
            && let Some(value) = T::from_number(number)
        {
            Ok(value)
        } else {
            Err(expected(T::EXPECTED, found))
        }
    }
}

impl<'de, T> Visitor<'de> for JsonVisitor<T>
where
    T: FromJson,
{
    type Value = T;

    fn expecting(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(T::EXPECTED)
    }

    fn visit_i64<E>(self, number: i64) -> Result<T, E>
    where
        E: Error,
    {
        Self::number(number as f32, number)
    }

    fn visit_u64<E>(self, number: u64) -> Result<T, E>
    where
        E: Error,
    {
        Self::number(number as f32, number)
    }

    fn visit_f64<E>(self, number: f64) -> Result<T, E>
    where
        E: Error,
    {
        Self::number(number as f32, format_args!("{number:?}"))
    }

    fn visit_str<E>(self, text: &str) -> Result<T, E>
    where
        E: Error,
    {
        T::from_text(text).ok_or_else(|| expected(T::EXPECTED, format_args!("{text:?}")))
    }

    fn visit_seq<A>(self, list: A) -> Result<T, A::Error>
    where
        A: SeqAccess<'de>,
    {
        T::from_list(list)
    }

    fn visit_map<A>(self, object: A) -> Result<T, A::Error>
    where
        A: MapAccess<'de>,
    {
        T::from_object(object)
    }
}
