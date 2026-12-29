use super::{
    FromScript,
    opaque,
};
use crate::api::{
    ScriptResult,
    mismatch,
};
use decal::prelude::*;
use rhai::Dynamic;

opaque!(
    CompositeOperator,
    ImagePaint,
    LightSource,
    LinearGradient,
    Pattern,
    RadialGradient,
    TransferFunction,
);

impl FromScript for Color {
    fn from_script(value: Dynamic) -> ScriptResult<Self> {
        match value.try_cast_result() {
            Ok(color) => Ok(color),
            Err(value) if value.is_string() => Ok(Color::parse(&value.to_string())),
            Err(value) => Err(mismatch("a color", &value)),
        }
    }
}

/// Reads the first of the types that a script value has.
macro_rules! first_of {
    ($value:ident, $expected:literal, [$($ty:ty),*]) => {{
        $(if $value.is::<$ty>() {
            return Ok($value.cast::<$ty>().into());
        })*
        Err(mismatch($expected, &$value))
    }};
}

impl FromScript for Paint {
    fn from_script(value: Dynamic) -> ScriptResult<Self> {
        if value.is_unit() {
            return Ok(Paint::none());
        }

        first_of!(
            value,
            "a color or another paint",
            [
                Color,
                LinearGradient,
                RadialGradient,
                Pattern,
                ImagePaint,
                Paint
            ]
        )
    }
}

impl FromScript for PaintLayer {
    fn from_script(value: Dynamic) -> ScriptResult<Self> {
        match value.try_cast_result() {
            Ok(layer) => Ok(layer),
            Err(value) => Paint::from_script(value).map(Into::into),
        }
    }
}

impl FromScript for Stop {
    fn from_script(value: Dynamic) -> ScriptResult<Self> {
        let values = match value.try_cast_result() {
            Ok(stop) => return Ok(stop),
            Err(value) if value.is_array() => value,
            Err(value) => return Err(mismatch("a gradient stop", &value)),
        };
        let list = Vec::<Dynamic>::from_script(values.clone())?;

        if list.first().is_some_and(Dynamic::is::<Color>) {
            <(Color, f32)>::from_script(values).map(Into::into)
        } else if list.len() == 3 {
            <(f32, Color, f32)>::from_script(values).map(Into::into)
        } else {
            <(f32, Color)>::from_script(values).map(Into::into)
        }
    }
}

impl FromScript for ImageSource {
    fn from_script(value: Dynamic) -> ScriptResult<Self> {
        match value.try_cast_result() {
            Ok(source) => Ok(source),
            Err(value) => String::from_script(value).map(Into::into),
        }
    }
}

impl FromScript for Filter {
    fn from_script(value: Dynamic) -> ScriptResult<Self> {
        if value.is_array() {
            return Vec::<Filter>::from_script(value).map(Into::into);
        }

        first_of!(value, "a filter", [Filter])
    }
}

impl FromScript for FilterInput {
    fn from_script(value: Dynamic) -> ScriptResult<Self> {
        first_of!(value, "a filter input", [FilterInput, PrimitiveNode])
    }
}
