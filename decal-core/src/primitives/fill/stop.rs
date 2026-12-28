use crate::{
    macros::{
        nf32,
        properties,
    },
    primitives::Color,
    utils::ElementWriter,
};
#[cfg(feature = "serde")]
use json::OffsetPct;
use smart_default::SmartDefault;
use std::fmt::{
    Display,
    Formatter,
};
use strict_num::NormalizedF32;

/// The color stop within a gradient definition.
#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone, SmartDefault)]
pub struct Stop {
    #[default(NormalizedF32::ZERO)]
    offset: NormalizedF32,
    color: Color,
    #[default(NormalizedF32::ONE)]
    opacity: NormalizedF32,
}

properties!(Stop {
    /// The position in the gradient.
    "offset" => [offset] as Number,
    /// The color.
    "color" => [color],
    /// The opacity of the color.
    "opacity" => [opacity] as Number,
    input {
        /// The position in the gradient as a percentage.
        "offset_pct" => [offset] as OffsetPct,
    }
});

impl Stop {
    /// Creates a new [`Stop`] instance.
    pub fn new() -> Self {
        Stop::default()
    }

    /// Sets the offset of the stop within the gradient.
    ///
    /// The offset is in `0.0..=1.0`.
    pub fn offset(mut self, offset: f32) -> Self {
        self.offset = nf32!(offset);
        self
    }

    /// Sets the offset of the stop using a percentage value.
    ///
    /// The offset is in `0.0..=100.0`.
    pub fn offset_pct(self, offset: f32) -> Self {
        self.offset(offset / 100.0)
    }

    /// Sets the color of the gradient stop.
    pub fn color<T>(mut self, color: T) -> Self
    where
        T: Into<Color>,
    {
        self.color = color.into();
        self
    }

    /// Sets the opacity of the gradient stop.
    ///
    /// `0.0` is fully transparent and `1.0` is fully opaque.
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = nf32!(opacity);
        self
    }
}

impl Display for Stop {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        ElementWriter::new(f, "stop")?
            .attr("stop-color", (self.color,))?
            .attr("offset", self.offset)?
            .attr_if(
                "stop-opacity",
                self.opacity,
                self.opacity != NormalizedF32::ONE,
            )?
            .close()
    }
}

impl From<(f32, Color)> for Stop {
    fn from((offset, color): (f32, Color)) -> Self {
        Stop::new().offset(offset).color(color)
    }
}

impl From<(Color, f32)> for Stop {
    fn from((color, opacity): (Color, f32)) -> Self {
        Stop::new().color(color).opacity(opacity)
    }
}

impl From<(f32, Color, f32)> for Stop {
    fn from((offset, color, opacity): (f32, Color, f32)) -> Self {
        Stop::new().offset(offset).color(color).opacity(opacity)
    }
}

#[cfg(feature = "serde")]
mod json {
    use super::Stop;
    use crate::{
        json::{
            FromJson,
            Keys,
            impl_deserialize,
            read_object,
            schema::impl_schema,
            write_object,
        },
        primitives::Color,
    };
    use serde::{
        Deserialize,
        Serialize,
        Serializer,
        de::{
            Error,
            MapAccess,
            SeqAccess,
            value::SeqAccessDeserializer,
        },
    };
    use strict_num::NormalizedF32;

    impl Serialize for Stop {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            write_object(self, &Self::default(), serializer)
        }
    }

    impl_deserialize!([] Stop);

    impl FromJson for Stop {
        const EXPECTED: &'static str = r#"a stop object or a list like [0.5, "red"]"#;

        fn from_list<'de, A>(list: A) -> Result<Self, A::Error>
        where
            A: SeqAccess<'de>,
        {
            use StopValue::{
                Color,
                Number,
            };

            let values: Vec<StopValue> = Vec::deserialize(SeqAccessDeserializer::new(list))?;

            match values[..] {
                [Number(offset), Color(color)] => Ok((offset.get(), color).into()),
                [Color(color), Number(opacity)] => Ok((color, opacity.get()).into()),
                [Number(offset), Color(color), Number(opacity)] => {
                    Ok((offset.get(), color, opacity.get()).into())
                }
                _ => Err(A::Error::custom(
                    r#"expected a stop like [0.5, "red"], ["red", 0.8] or [0.5, "red", 0.8]"#,
                )),
            }
        }

        fn from_object<'de, A>(object: A) -> Result<Self, A::Error>
        where
            A: MapAccess<'de>,
        {
            read_object("stop", Self::new(), object, Keys::default())
        }
    }

    /// A value of a stop that is a list.
    enum StopValue {
        /// The offset or the opacity.
        Number(NormalizedF32),
        Color(Color),
    }

    impl_deserialize!([] StopValue);

    impl FromJson for StopValue {
        const EXPECTED: &'static str = "a number from 0 to 1 or a CSS color";

        fn from_number(number: f32) -> Option<Self> {
            NormalizedF32::new(number).map(Self::Number)
        }

        fn from_text(text: &str) -> Option<Self> {
            Color::from_text(text).map(Self::Color)
        }
    }

    impl_schema!("Stop" [] Stop, |generator| {
        use crate::json::Number;

        /// The offset or the opacity.
        type Fraction = Number<NormalizedF32>;

        json_schema!({
            "description": "A color of a gradient as an object, or a list with the offset, the \
                            color and the opacity. The list needs only one of the numbers.",
            "anyOf": [
                object_schema("StopObject", &Self::new(), generator),
                generator.subschema_for::<(Fraction, Color)>(),
                generator.subschema_for::<(Color, Fraction)>(),
                generator.subschema_for::<(Fraction, Color, Fraction)>(),
            ],
        })
    });

    /// The offset of a stop as a percentage.
    pub(super) struct OffsetPct(pub(super) NormalizedF32);

    impl_deserialize!([] OffsetPct);

    impl FromJson for OffsetPct {
        const EXPECTED: &'static str = "a number from 0 to 100";

        fn from_number(number: f32) -> Option<Self> {
            NormalizedF32::new(number / 100.0).map(Self)
        }
    }

    impl_schema!(inline [] OffsetPct, |_| json_schema!({
        "type": "number",
        "minimum": 0,
        "maximum": 100,
    }));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::assert_xml;

    #[test]
    fn renders() {
        assert_xml(
            Stop::new().to_string(),
            r#"<stop offset="0" stop-color="rgb(0,0,0)" />"#,
        );
    }

    #[test]
    fn renders_with_attrs() {
        assert_xml(
            Stop::new()
                .offset(0.5)
                .color([1, 2, 3])
                .opacity(0.65)
                .to_string(),
            r#"
<stop
    offset="0.5"
    stop-color="rgb(1,2,3)"
    stop-opacity="0.65"
/>
"#,
        );
    }

    //

    #[test]
    fn from_offset_and_color() {
        assert_eq!(
            Stop::from((0.25, Color::rgb(1, 2, 3))),
            Stop::new().offset(0.25).color([1, 2, 3])
        );
    }

    #[test]
    fn from_color_and_opacity() {
        assert_eq!(
            Stop::from((Color::rgb(1, 2, 3), 0.5)),
            Stop::new().opacity(0.5).color([1, 2, 3])
        );
    }

    #[test]
    fn from_offset_color_and_opacity() {
        assert_eq!(
            Stop::from((0.2, Color::rgb(1, 2, 3), 0.5)),
            Stop::new().offset(0.2).opacity(0.5).color([1, 2, 3])
        );
    }

    #[test]
    fn sets_offset_from_percentage() {
        assert_eq!(Stop::new().offset_pct(50.0), Stop::new().offset(0.5));
    }
}
