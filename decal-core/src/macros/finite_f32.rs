/// Creates a [`FiniteF32`] from a value convertible into `f32`.
///
/// NaN and infinite values are replaced with `default`, or with zero when no
/// default is given.
///
/// - `ff32!(expr)`
/// - `ff32!(expr, default)`
///
/// [`FiniteF32`]: strict_num::FiniteF32
macro_rules! ff32 {
    ($expr:expr) => {
        strict_num::FiniteF32::new($expr.into()).unwrap_or_default()
    };
    ($expr:expr, $default:expr) => {
        strict_num::FiniteF32::new($expr.into())
            .unwrap_or_else(|| strict_num::FiniteF32::new($default.into()).unwrap_or_default())
    };
}

pub(crate) use ff32;
