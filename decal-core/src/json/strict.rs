use super::{
    Key,
    conflict,
    expected,
    schema::impl_schema,
};
use serde::{
    Deserialize,
    Deserializer,
    de::{
        DeserializeSeed,
        EnumAccess,
        Error,
        IntoDeserializer,
        MapAccess,
        Unexpected,
        VariantAccess,
        Visitor,
        value::MapAccessDeserializer,
    },
    forward_to_deserialize_any,
};
use std::fmt::{
    Arguments,
    Formatter,
};

/// Reads integers, structs and enums more strictly than `serde_json`.
pub(crate) struct Strict<T>(pub(crate) T);

impl<'de, T> Deserialize<'de> for Strict<T>
where
    T: Deserialize<'de>,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        T::deserialize(StrictDeserializer(deserializer)).map(Self)
    }
}

impl_schema!(inline [T: JsonSchema] Strict<T>, |generator| generator.subschema_for::<T>());

/// Reads the field of a struct.
#[cfg(feature = "grid")]
pub(crate) fn read_strict<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    let Strict(value) = Strict::deserialize(deserializer)?;
    Ok(value)
}

/// Reads an enum from an object.
pub(crate) fn read_variant<'de, A, T>(object: A) -> Result<T, A::Error>
where
    A: MapAccess<'de>,
    T: Deserialize<'de>,
{
    let Strict(value) = Strict::deserialize(MapAccessDeserializer::new(object))?;
    Ok(value)
}

struct StrictDeserializer<D>(D);

/// Implements the methods for integers with a description of their values.
macro_rules! deserialize_integers {
    ($($method:ident => $expected:expr,)*) => {$(
        fn $method<V>(self, visitor: V) -> Result<V::Value, D::Error>
        where
            V: Visitor<'de>,
        {
            self.0.deserialize_any(IntegerVisitor {
                expected: $expected,
                visitor,
            })
        }
    )*};
}

impl<'de, D> Deserializer<'de> for StrictDeserializer<D>
where
    D: Deserializer<'de>,
{
    type Error = D::Error;

    fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, D::Error>
    where
        V: Visitor<'de>,
    {
        self.0.deserialize_any(visitor)
    }

    fn deserialize_option<V>(self, visitor: V) -> Result<V::Value, D::Error>
    where
        V: Visitor<'de>,
    {
        // already checked for `null`
        visitor.visit_some(self)
    }

    fn deserialize_newtype_struct<V>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, D::Error>
    where
        V: Visitor<'de>,
    {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_struct<V>(
        self,
        _name: &'static str,
        _fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, D::Error>
    where
        V: Visitor<'de>,
    {
        self.0.deserialize_map(visitor)
    }

    fn deserialize_enum<V>(
        self,
        _name: &'static str,
        variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, D::Error>
    where
        V: Visitor<'de>,
    {
        self.0.deserialize_any(EnumVisitor { variants, visitor })
    }

    deserialize_integers! {
        deserialize_i16 => format_args!("a whole number from {} to {}", i16::MIN, i16::MAX),
        deserialize_u8 => format_args!("a whole number from 0 to {}", u8::MAX),
        deserialize_u16 => format_args!("a whole number from 0 to {}", u16::MAX),
        deserialize_u32 => format_args!("a whole number from 0 to {}", u32::MAX),
        deserialize_u64 => format_args!("a whole number of at least 0"),
    }

    forward_to_deserialize_any! {
        bool i8 i32 i64 i128 u128 f32 f64 char str string bytes byte_buf unit unit_struct seq tuple
        tuple_struct map identifier ignored_any
    }
}

struct IntegerVisitor<'a, V> {
    /// Describes the valid values in errors.
    expected: Arguments<'a>,
    visitor: V,
}

impl<'de, V> Visitor<'de> for IntegerVisitor<'_, V>
where
    V: Visitor<'de>,
{
    type Value = V::Value;

    fn expecting(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(self.expected)
    }

    fn visit_i64<E>(self, number: i64) -> Result<V::Value, E>
    where
        E: Error,
    {
        self.visitor
            .visit_i64(number)
            .map_err(|_: E| expected(self.expected, number))
    }

    fn visit_u64<E>(self, number: u64) -> Result<V::Value, E>
    where
        E: Error,
    {
        self.visitor
            .visit_u64(number)
            .map_err(|_: E| expected(self.expected, number))
    }

    fn visit_f64<E>(self, number: f64) -> Result<V::Value, E>
    where
        E: Error,
    {
        let integer = number as i64;

        // `3.0` is same as `3`
        if integer as f64 == number {
            self.visit_i64(integer)
        } else {
            Err(expected(self.expected, format_args!("{number:?}")))
        }
    }
}

struct EnumVisitor<V> {
    variants: &'static [&'static str],
    visitor: V,
}

impl<'de, V> Visitor<'de> for EnumVisitor<V>
where
    V: Visitor<'de>,
{
    type Value = V::Value;

    fn expecting(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "one of `{}`", self.variants.join("`, `"))
    }

    fn visit_str<E>(self, name: &str) -> Result<V::Value, E>
    where
        E: Error,
    {
        let is_variant = self.variants.contains(&name);
        let value = self.visitor.visit_enum(name.into_deserializer());

        if is_variant {
            value.map_err(|_: E| E::custom(format_args!("`{name}` needs a value")))
        } else {
            value
        }
    }

    fn visit_map<A>(self, mut object: A) -> Result<V::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let Some(Key(name)) = object.next_key()? else {
            return Err(A::Error::invalid_type(Unexpected::Map, &self));
        };
        let value = self.visitor.visit_enum(Variant {
            name: &name,
            object: &mut object,
        })?;

        match object.next_key()? {
            Some(Key(other)) => Err(conflict(&name, &other)),
            None => Ok(value),
        }
    }
}

/// A variant whose value is the next value of an object.
struct Variant<'a, A> {
    name: &'a str,
    object: &'a mut A,
}

impl<'de, A> EnumAccess<'de> for Variant<'_, A>
where
    A: MapAccess<'de>,
{
    type Error = A::Error;
    type Variant = Self;

    fn variant_seed<S>(self, seed: S) -> Result<(S::Value, Self), A::Error>
    where
        S: DeserializeSeed<'de>,
    {
        let variant = seed.deserialize(self.name.into_deserializer())?;
        Ok((variant, self))
    }
}

impl<'de, A> VariantAccess<'de> for Variant<'_, A>
where
    A: MapAccess<'de>,
{
    type Error = A::Error;

    fn unit_variant(self) -> Result<(), A::Error> {
        Err(A::Error::custom(format_args!(
            "`{}` has no value",
            self.name
        )))
    }

    fn newtype_variant_seed<S>(self, seed: S) -> Result<S::Value, A::Error>
    where
        S: DeserializeSeed<'de>,
    {
        self.object.next_value_seed(StrictSeed(seed))
    }

    fn tuple_variant<V>(self, _len: usize, visitor: V) -> Result<V::Value, A::Error>
    where
        V: Visitor<'de>,
    {
        // no enum has a variant with a list of fields
        Err(A::Error::invalid_type(Unexpected::TupleVariant, &visitor))
    }

    fn struct_variant<V>(
        self,
        _fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, A::Error>
    where
        V: Visitor<'de>,
    {
        self.object.next_value_seed(Fields(visitor))
    }
}

/// Reads the value of a variant.
struct StrictSeed<S>(S);

impl<'de, S> DeserializeSeed<'de> for StrictSeed<S>
where
    S: DeserializeSeed<'de>,
{
    type Value = S::Value;

    fn deserialize<D>(self, deserializer: D) -> Result<S::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        self.0.deserialize(StrictDeserializer(deserializer))
    }
}

/// Reads the fields of a variant from an object.
struct Fields<V>(V);

impl<'de, V> DeserializeSeed<'de> for Fields<V>
where
    V: Visitor<'de>,
{
    type Value = V::Value;

    fn deserialize<D>(self, deserializer: D) -> Result<V::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_map(self.0)
    }
}
