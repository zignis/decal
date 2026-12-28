use super::{
    FromJson,
    impl_deserialize,
    schema::impl_schema,
};
use serde::{
    Deserialize,
    Deserializer,
    Serialize,
    Serializer,
};
use strict_num::{
    FiniteF32,
    NormalizedF32,
    PositiveF32,
};

/// A type with the values of an [`f32`].
pub(crate) trait Numeric: Copy {
    /// Describes the valid numbers in errors.
    const EXPECTED: &'static str;

    /// Returns [`None`] if the finite number is not valid.
    fn from_f32(number: f32) -> Option<Self>;

    /// Returns [`None`] if there is no number.
    fn to_f32(self) -> Option<f32>;
}

impl Numeric for f32 {
    const EXPECTED: &'static str = FiniteF32::EXPECTED;

    fn from_f32(number: f32) -> Option<Self> {
        Some(number)
    }

    fn to_f32(self) -> Option<f32> {
        Some(self)
    }
}

impl<T> Numeric for Option<T>
where
    T: Numeric,
{
    const EXPECTED: &'static str = T::EXPECTED;

    fn from_f32(number: f32) -> Option<Self> {
        T::from_f32(number).map(Some)
    }

    fn to_f32(self) -> Option<f32> {
        self.and_then(T::to_f32)
    }
}

macro_rules! impl_numeric {
    ($ty:ident, $expected:literal) => {
        impl Numeric for $ty {
            const EXPECTED: &'static str = $expected;

            fn from_f32(number: f32) -> Option<Self> {
                Self::new(number)
            }

            fn to_f32(self) -> Option<f32> {
                Some(self.get())
            }
        }
    };
}

impl_numeric!(FiniteF32, "a number");
impl_numeric!(PositiveF32, "a number of at least 0");
impl_numeric!(NormalizedF32, "a number from 0 to 1");

/// The largest number up to which an [`f32`] can be every int.
const MAX_INTEGER: f32 = (1 << f32::MANTISSA_DIGITS) as f32;

/// Reads and writes a number (int are written without a fraction).
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Number<T>(pub(crate) T);

impl<T> Serialize for Number<T>
where
    T: Numeric,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let Some(number) = self.0.to_f32() else {
            return serializer.serialize_none();
        };

        let number = finite(number)?;
        let integer = number as i32;

        // `-0.0` is not an integer
        if number.abs() <= MAX_INTEGER && (integer as f32).to_bits() == number.to_bits() {
            serializer.serialize_i32(integer)
        } else {
            serializer.serialize_f32(number)
        }
    }
}

impl_deserialize!([T: Numeric] Number<T>);

impl<T> FromJson for Number<T>
where
    T: Numeric,
{
    const EXPECTED: &'static str = T::EXPECTED;

    fn from_number(number: f32) -> Option<Self> {
        T::from_f32(number).map(Self)
    }
}

impl_schema!(inline [T: Numeric] Number<T>, |_| {
    let mut schema = json_schema!({ "type": "number" });

    if T::from_f32(-1.0).is_none() {
        schema.insert("minimum".to_string(), 0.into());
    }

    if T::from_f32(2.0).is_none() {
        schema.insert("maximum".to_string(), 1.into());
    }

    schema
});

/// Returns an error if JSON cannot have the number.
pub(crate) fn finite<E>(number: f32) -> Result<f32, E>
where
    E: serde::ser::Error,
{
    if number.is_finite() {
        Ok(number)
    } else {
        Err(E::custom(format_args!(
            "JSON cannot have the number {number}"
        )))
    }
}

/// Reads and writes a list of numbers.
pub(crate) struct Numbers<T>(pub(crate) Vec<T>);

impl<T> Serialize for Numbers<T>
where
    T: Numeric,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        Self::serialize(&self.0, serializer)
    }
}

impl<'de, T> Deserialize<'de> for Numbers<T>
where
    T: Numeric,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Self::deserialize(deserializer).map(Self)
    }
}

impl_schema!(inline [T: Numeric] Numbers<T>, |generator| {
    generator.subschema_for::<Vec<Number<T>>>()
});

/// The functions for the `with` attribute of serde.
impl<T> Number<T>
where
    T: Numeric,
{
    pub(crate) fn serialize<S>(value: &T, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        Serialize::serialize(&Self(*value), serializer)
    }

    pub(crate) fn deserialize<'de, D>(deserializer: D) -> Result<T, D::Error>
    where
        D: Deserializer<'de>,
    {
        let Self(value) = Deserialize::deserialize(deserializer)?;
        Ok(value)
    }
}

/// The functions for the `with` attribute of serde.
impl<T> Numbers<T>
where
    T: Numeric,
{
    pub(crate) fn serialize<S>(values: &[T], serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.collect_seq(values.iter().copied().map(Number))
    }

    pub(crate) fn deserialize<'de, D>(deserializer: D) -> Result<Vec<T>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let numbers: Vec<Number<T>> = Vec::deserialize(deserializer)?;
        Ok(numbers.into_iter().map(|Number(value)| value).collect())
    }
}

/// Returns a fraction as a percentage. Reading it returns the same fraction as
/// only the decimal point is moved.
pub(crate) fn percent(fraction: f32) -> String {
    let percent: Result<f64, _> = format!("{fraction}e2").parse();
    format!("{}%", percent.unwrap_or_default())
}

/// Parses a percentage into a fraction.
pub(crate) fn parse_percent(text: &str) -> Option<FiniteF32> {
    parse_number(text.strip_suffix('%')?, -2)
}

/// Parses a decimal number and moves its decimal point.
pub(crate) fn parse_number(text: &str, exponent: i32) -> Option<FiniteF32> {
    FiniteF32::new(format!("{text}e{exponent}").parse().ok()?)
}

/// Returns [`None`] if the number is not a [`u16`].
pub(crate) fn integer(number: f32) -> Option<u16> {
    let integer = number as u16;

    if f32::from(integer) == number {
        Some(integer)
    } else {
        None
    }
}
