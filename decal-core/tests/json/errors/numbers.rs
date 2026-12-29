use decal::prelude::Scene;
use serde::{
    Deserialize,
    Deserializer,
    de::{
        IntoDeserializer,
        Visitor,
        value::{
            Error,
            MapDeserializer,
        },
    },
    forward_to_deserialize_any,
};

/// A value of js with numbers that JSON cannot have.
enum JsValue {
    Number(f64),
    Text(&'static str),
    Object(Vec<(&'static str, JsValue)>),
}

impl IntoDeserializer<'_> for JsValue {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self {
        self
    }
}

impl<'de> Deserializer<'de> for JsValue {
    type Error = Error;

    fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, Error>
    where
        V: Visitor<'de>,
    {
        match self {
            Self::Number(number) => visitor.visit_f64(number),
            Self::Text(text) => visitor.visit_str(text),
            Self::Object(entries) => visitor.visit_map(MapDeserializer::new(entries.into_iter())),
        }
    }

    fn deserialize_option<V>(self, visitor: V) -> Result<V::Value, Error>
    where
        V: Visitor<'de>,
    {
        visitor.visit_some(self)
    }

    forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf unit
        unit_struct newtype_struct seq tuple tuple_struct map struct enum identifier ignored_any
    }
}

#[test]
fn numbers_are_finite() {
    use JsValue::{
        Number,
        Object,
        Text,
    };

    for (background, expected) in [
        (
            vec![
                ("type", Text("layer")),
                ("paint", Text("red")),
                ("opacity", Number(f64::NAN)),
            ],
            "background.opacity: expected a number from 0 to 1, found NaN",
        ),
        // value is read before the type is known
        (
            vec![
                ("opacity", Number(f64::NAN)),
                ("paint", Text("red")),
                ("type", Text("layer")),
            ],
            "background.opacity: expected a number, found NaN",
        ),
        (
            vec![
                ("x1", Number(f64::INFINITY)),
                ("type", Text("linear_gradient")),
            ],
            "background.x1: expected a number, found inf",
        ),
    ] {
        let scene = Object(vec![
            ("type", Text("row")),
            ("background", Object(background)),
        ]);
        let error = Scene::deserialize(scene).unwrap_err();

        assert_eq!(error.to_string(), expected);
    }
}
