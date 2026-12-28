use super::Drawable;
#[cfg(feature = "serde")]
pub(crate) use json::Ratio;

/// Capability for configuring a fixed aspect ratio on node.
pub trait AspectRatio: Drawable {
    /// Square aspect ratio of 1:1.
    const SQUARE: f32 = 1.0;

    /// A 3:2 aspect ratio.
    const THREE_TWO: f32 = 3.0 / 2.0;

    /// A 4:3 aspect ratio.
    const FOUR_THREE: f32 = 4.0 / 3.0;

    /// A 16:9 aspect ratio.
    const SIXTEEN_NINE: f32 = 16.0 / 9.0;

    /// A 9:16 aspect ratio.
    const NINE_SIXTEEN: f32 = 9.0 / 16.0;

    /// Sets an aspect ratio on the node.
    ///
    /// The ratio is the width divided by the height.
    fn aspect_ratio<T>(mut self, value: T) -> Self
    where
        T: Into<Option<f32>>,
    {
        self.style_mut().aspect_ratio = value.into();
        self
    }

    /// Sets the aspect ratio to `1:1`.
    fn aspect_square(self) -> Self {
        self.aspect_ratio(Self::SQUARE)
    }

    /// Sets the aspect ratio to `3:2`.
    fn aspect_three_two(self) -> Self {
        self.aspect_ratio(Self::THREE_TWO)
    }

    /// Sets the aspect ratio to `4:3`.
    fn aspect_four_three(self) -> Self {
        self.aspect_ratio(Self::FOUR_THREE)
    }

    /// Sets the aspect ratio to `16:9`.
    fn aspect_sixteen_nine(self) -> Self {
        self.aspect_ratio(Self::SIXTEEN_NINE)
    }

    /// Sets the aspect ratio to `9:16`.
    fn aspect_nine_sixteen(self) -> Self {
        self.aspect_ratio(Self::NINE_SIXTEEN)
    }
}

#[cfg(feature = "serde")]
mod json {
    use super::AspectRatio;
    use crate::{
        builders::Block,
        json::{
            FromJson,
            Number,
            from_name,
            impl_deserialize,
            schema::impl_schema,
        },
    };
    use serde::{
        Deserialize,
        Serialize,
        Serializer,
    };

    /// The name of an aspect ratio.
    #[derive(Deserialize)]
    #[serde(rename_all = "snake_case")]
    #[cfg_attr(feature = "schemars", derive(schemars::JsonSchema), schemars(inline))]
    enum RatioName {
        /// The aspect ratio 1:1.
        Square,
        /// The aspect ratio 3:2.
        ThreeTwo,
        /// The aspect ratio 4:3.
        FourThree,
        /// The aspect ratio 16:9.
        SixteenNine,
        /// The aspect ratio 9:16.
        NineSixteen,
    }

    /// An aspect ratio written as a number.
    pub(crate) struct Ratio(pub(crate) Option<f32>);

    impl_deserialize!([] Ratio);

    impl FromJson for Ratio {
        const EXPECTED: &'static str = r#"a number or a ratio like "square" / "sixteen_nine""#;

        fn from_number(number: f32) -> Option<Self> {
            Some(Self(Some(number)))
        }

        fn from_text(text: &str) -> Option<Self> {
            let ratio = match from_name(text)? {
                RatioName::Square => Block::SQUARE,
                RatioName::ThreeTwo => Block::THREE_TWO,
                RatioName::FourThree => Block::FOUR_THREE,
                RatioName::SixteenNine => Block::SIXTEEN_NINE,
                RatioName::NineSixteen => Block::NINE_SIXTEEN,
            };

            Some(Self(Some(ratio)))
        }
    }

    impl Serialize for Ratio {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            Number(self.0).serialize(serializer)
        }
    }

    impl_schema!("AspectRatio" [] Ratio, |generator| json_schema!({
        "anyOf": [{ "type": "number" }, generator.subschema_for::<RatioName>()],
    }));
}
