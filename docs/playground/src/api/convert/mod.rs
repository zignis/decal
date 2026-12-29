use super::{
    ScriptResult,
    mismatch,
};
pub(super) use geometry::{
    AnyLength,
    FloatPair,
};
use rhai::Dynamic;

mod geometry;
mod paint;

/// A type that can be read from a script value.
pub(super) trait FromScript: Sized {
    fn from_script(value: Dynamic) -> ScriptResult<Self>;
}

/// Implements [`FromScript`] for types that are created by a function.
macro_rules! opaque {
    ($($ty:ty),* $(,)?) => {$(
        impl $crate::api::convert::FromScript for $ty {
            fn from_script(value: rhai::Dynamic) -> $crate::api::ScriptResult<Self> {
                value.try_cast_result().map_err(|value| {
                    $crate::api::mismatch(concat!("`", stringify!($ty), "`"), &value)
                })
            }
        }
    )*};
}

pub(super) use opaque;

impl FromScript for f32 {
    fn from_script(value: Dynamic) -> ScriptResult<Self> {
        match (value.as_float(), value.as_int()) {
            (Ok(value), _) => Ok(value),
            (_, Ok(value)) => Ok(value as f32),
            _ => Err(mismatch("a number", &value)),
        }
    }
}

macro_rules! integers {
    ($($ty:ident),*) => {$(
        impl FromScript for $ty {
            fn from_script(value: Dynamic) -> ScriptResult<Self> {
                let number = value.as_int().map_err(|_| mismatch("an integer", &value))?;
                $ty::try_from(number)
                    .map_err(|_| format!("{number} is out of range for `{}`", stringify!($ty)).into())
            }
        }
    )*};
}

integers!(i16, u16, u32, u64, u8, usize);

impl FromScript for bool {
    fn from_script(value: Dynamic) -> ScriptResult<Self> {
        value.as_bool().map_err(|_| mismatch("a bool", &value))
    }
}

impl FromScript for String {
    fn from_script(value: Dynamic) -> ScriptResult<Self> {
        if !value.is_string() {
            return Err(mismatch("a string", &value));
        }

        Ok(value.to_string())
    }
}

/// `None` is the unit value in scripts.
impl<T: FromScript> FromScript for Option<T> {
    fn from_script(value: Dynamic) -> ScriptResult<Self> {
        if value.is_unit() {
            return Ok(None);
        }

        T::from_script(value).map(Some)
    }
}

/// Reads a list or a single value as a list of one.
impl<T: FromScript> FromScript for Vec<T> {
    fn from_script(value: Dynamic) -> ScriptResult<Self> {
        if !value.is_array() {
            return Ok(vec![T::from_script(value)?]);
        }

        value
            .cast::<rhai::Array>()
            .into_iter()
            .map(T::from_script)
            .collect()
    }
}

impl<T: FromScript, const N: usize> FromScript for [T; N] {
    fn from_script(value: Dynamic) -> ScriptResult<Self> {
        let values = Vec::from_script(value)?;
        let len = values.len();
        values
            .try_into()
            .map_err(|_| format!("expected {N} values, found {len}").into())
    }
}

macro_rules! tuples {
    ($($len:literal: $($name:ident)*;)*) => {$(
        impl<$($name: FromScript),*> FromScript for ($($name,)*) {
            fn from_script(value: Dynamic) -> ScriptResult<Self> {
                let values = <[Dynamic; $len]>::from_script(value)?;
                let mut values = values.into_iter();
                Ok(($($name::from_script(values.next().unwrap_or_default())?,)*))
            }
        }
    )*};
}

tuples! {
    2: A B;
    3: A B C;
    4: A B C D;
}

impl FromScript for Dynamic {
    fn from_script(value: Dynamic) -> ScriptResult<Self> {
        Ok(value)
    }
}
