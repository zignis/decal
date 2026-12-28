use super::Preset;
use crate::{
    filters::{
        Filter,
        primitives::Primitives,
    },
    json::{
        FromJson,
        Keys,
        Number,
        impl_deserialize,
        read_object,
        schema::impl_schema,
        write_object,
    },
    macros::properties,
    primitives::Color,
};
use serde::{
    Serialize,
    Serializer,
    de::MapAccess,
    ser::SerializeMap,
};
use strict_num::FiniteF32;

const DROP_SHADOW: &str = "drop_shadow";

/// Writes a preset with the key of its method.
pub(crate) fn write_preset<M>(preset: Preset, object: &mut M) -> Result<(), M::Error>
where
    M: SerializeMap,
{
    let (key, amount) = match preset {
        Preset::Blur(amount) => ("blur", amount),
        Preset::Brightness(amount) => ("brightness", amount),
        Preset::Contrast(amount) => ("contrast", amount),
        Preset::DropShadow {
            dx,
            dy,
            blur_amount,
            color,
        } => {
            let shadow = Shadow {
                dx,
                dy,
                blur_amount,
                color,
            };
            return object.serialize_entry(DROP_SHADOW, &shadow);
        }
        Preset::Grayscale(amount) => ("grayscale", amount),
        Preset::HueRotate(angle) => ("hue_rotate", angle),
        Preset::Invert(amount) => ("invert", amount),
        Preset::Opacity(amount) => ("opacity", amount),
        Preset::Posterize(levels) => return object.serialize_entry("posterize", &levels),
        Preset::Saturate(amount) => ("saturate", amount),
        Preset::Sepia(amount) => ("sepia", amount),
    };

    object.serialize_entry(key, &Number(amount))
}

/// A preset or a list of primitives.
#[derive(Default)]
pub(crate) struct Effect {
    pub(crate) filter: Option<Filter>,
}

properties!(Effect {
    input {
        /// The primitives of a custom filter. The last one is the result.
        "primitives" => [filter] with |Primitives(primitives)| [Some(Filter {
            primitives,
            ..Filter::default()
        })],
        /// Blurs the content. The value is the standard deviation of the blur.
        "blur" => [filter] with |Number(amount)| [Some(Filter::blur(amount))],
        /// Changes the brightness. `1` keeps the colors.
        "brightness" => [filter] with |Number(amount)| [Some(Filter::brightness(amount))],
        /// Changes the contrast. `1` keeps the colors.
        "contrast" => [filter] with |Number(amount)| [Some(Filter::contrast(amount))],
        /// Adds a shadow behind the content.
        "drop_shadow" => [filter] with |shadow: Shadow| [Some(Filter::drop_shadow(
            shadow.dx.get(),
            shadow.dy.get(),
            shadow.blur_amount.get(),
            shadow.color,
        ))],
        /// Removes the colors. `0` keeps them and `1` removes them.
        "grayscale" => [filter] with |Number(amount)| [Some(Filter::grayscale(amount))],
        /// Rotates the hue of the colors by an angle in degrees.
        "hue_rotate" => [filter] with |Number(angle)| [Some(Filter::hue_rotate(angle))],
        /// Inverts the colors. `0` keeps them and `1` inverts them.
        "invert" => [filter] with |Number(amount)| [Some(Filter::invert(amount))],
        /// Changes the opacity. `1` keeps the content opaque.
        "opacity" => [filter] with |Number(amount)| [Some(Filter::opacity(amount))],
        /// Reduces the number of colors to a number of levels per channel.
        "posterize" => [filter] with |levels| [Some(Filter::posterize(levels))],
        /// Changes the saturation. `1` keeps the colors.
        "saturate" => [filter] with |Number(amount)| [Some(Filter::saturate(amount))],
        /// Turns the colors into sepia. `0` keeps them and `1` replaces them.
        "sepia" => [filter] with |Number(amount)| [Some(Filter::sepia(amount))],
    }
});

/// The arguments of [`Filter::drop_shadow`].
#[derive(Default)]
struct Shadow {
    dx: FiniteF32,
    dy: FiniteF32,
    blur_amount: FiniteF32,
    color: Option<Color>,
}

properties!(Shadow {
    /// The horizontal offset of the shadow.
    "dx" => [dx] as Number,
    /// The vertical offset of the shadow.
    "dy" => [dy] as Number,
    /// The blur of the shadow.
    "blur_amount" => [blur_amount] as Number,
    /// The color of the shadow.
    "color" => [color],
});

impl Serialize for Shadow {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        write_object(self, &Self::default(), serializer)
    }
}

impl_deserialize!([] Shadow);

impl FromJson for Shadow {
    const EXPECTED: &'static str = "a drop_shadow object";

    fn from_object<'de, A>(object: A) -> Result<Self, A::Error>
    where
        A: MapAccess<'de>,
    {
        read_object(DROP_SHADOW, Self::default(), object, Keys::default())
    }
}

impl_schema!(inline [] Shadow, |generator| object_schema("Shadow", &Self::default(), generator));
