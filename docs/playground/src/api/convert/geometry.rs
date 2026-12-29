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
    PathData,
    PatternTransform,
    PreserveAspectRatio,
    Transform,
    ViewBox,
);

/// Result of `auto`, `pct`, `units` and `zero`.
#[derive(Debug, Clone, Copy)]
pub(in crate::api) enum AnyLength {
    Auto,
    Percent(f32),
    Units(f32),
    Zero,
}

impl FromScript for AnyLength {
    fn from_script(value: Dynamic) -> ScriptResult<Self> {
        if value.is::<Self>() {
            return Ok(value.cast());
        }

        f32::from_script(value.clone())
            .map(Self::Units)
            .map_err(|_| mismatch("a length", &value))
    }
}

impl FromScript for Length {
    fn from_script(value: Dynamic) -> ScriptResult<Self> {
        Ok(match AnyLength::from_script(value)? {
            AnyLength::Auto => Length::auto(),
            AnyLength::Percent(value) => Length::percent(value),
            AnyLength::Units(value) => Length::units(value),
            AnyLength::Zero => Length::zero(),
        })
    }
}

impl FromScript for LengthPercentage {
    fn from_script(value: Dynamic) -> ScriptResult<Self> {
        Ok(match AnyLength::from_script(value)? {
            AnyLength::Auto => return Err("`auto()` cannot be used here".into()),
            AnyLength::Percent(value) => Length::percent(value),
            AnyLength::Units(value) => Length::units(value),
            AnyLength::Zero => Length::zero(),
        })
    }
}

/// Reads one value for both axes or a value for each.
fn axes<T: FromScript + Copy>(value: Dynamic) -> ScriptResult<[T; 2]> {
    match Vec::from_script(value)?[..] {
        [both] => Ok([both, both]),
        [x, y] => Ok([x, y]),
        ref values => Err(format!("expected 1 or 2 values, found {}", values.len()).into()),
    }
}

/// Reads one to four values and repeats them for the missing sides.
fn sides<T: FromScript + Copy>(value: Dynamic) -> ScriptResult<[T; 4]> {
    match Vec::from_script(value)?[..] {
        [a] => Ok([a, a, a, a]),
        [a, b] => Ok([a, b, a, b]),
        [a, b, c] => Ok([a, b, c, b]),
        [a, b, c, d] => Ok([a, b, c, d]),
        ref values => Err(format!("expected 1 to 4 values, found {}", values.len()).into()),
    }
}

impl<T: FromScript + Copy> FromScript for Size<T> {
    fn from_script(value: Dynamic) -> ScriptResult<Self> {
        let [width, height] = axes(value)?;
        Ok(Size::from_values(width, height))
    }
}

impl<T: FromScript + Copy> FromScript for Point<T> {
    fn from_script(value: Dynamic) -> ScriptResult<Self> {
        let [x, y] = axes(value)?;
        Ok(Point::from_values(x, y))
    }
}

impl<T: FromScript + Copy> FromScript for Rect<T> {
    fn from_script(value: Dynamic) -> ScriptResult<Self> {
        let [top, right, bottom, left] = sides(value)?;
        Ok(Rect::from_values(top, right, bottom, left))
    }
}

impl<T: FromScript + Copy> FromScript for Corner<T> {
    fn from_script(value: Dynamic) -> ScriptResult<Self> {
        let [top_left, top_right, bottom_right, bottom_left] = sides(value)?;
        Ok(Corner::from_values(
            top_left,
            top_right,
            bottom_right,
            bottom_left,
        ))
    }
}

/// A number for both axes or a number for each.
#[derive(Clone, Copy)]
pub(in crate::api) struct FloatPair(f32, f32);

impl FromScript for FloatPair {
    fn from_script(value: Dynamic) -> ScriptResult<Self> {
        let [x, y] = axes(value)?;
        Ok(Self(x, y))
    }
}

impl IntoFloatPair for FloatPair {
    fn into_float_pair(self) -> (f32, f32) {
        (self.0, self.1)
    }
}

impl From<FloatPair> for PositiveF32Pair {
    fn from(value: FloatPair) -> Self {
        (value.0, value.1).into()
    }
}
