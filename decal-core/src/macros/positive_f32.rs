/// Creates a [`PositiveF32`] value with fallback handling for non-positive
/// inputs.
///
/// Negative, NaN and infinite values are replaced with `default` or with zero
/// when no default is given.
///
/// - `pf32!(expr)`
/// - `pf32!(expr, default)`
///
/// [`PositiveF32`]: strict_num::PositiveF32
macro_rules! pf32 {
    ($expr:expr) => {
        strict_num::PositiveF32::new($expr.into()).unwrap_or_default()
    };
    ($expr:expr, $default:expr) => {
        strict_num::PositiveF32::new($expr.into())
            .unwrap_or_else(|| strict_num::PositiveF32::new($default.into()).unwrap_or_default())
    };
}

pub(crate) use pf32;
