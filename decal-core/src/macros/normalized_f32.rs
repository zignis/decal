/// Creates a [`NormalizedF32`] from a value convertible into `f32` clamped to
/// `0.0..=1.0`.
///
/// [`NormalizedF32`]: strict_num::NormalizedF32
macro_rules! nf32 {
    ($expr:expr) => {
        strict_num::NormalizedF32::new_clamped($expr.into())
    };
}

pub(crate) use nf32;
