use crate::{
    filters::{
        Filter,
        presets::Preset,
    },
    macros::ff32,
};

impl Filter {
    /// Creates a gaussian blur filter effect with the specified standard
    /// deviation.
    ///
    /// # Reference
    ///
    /// <https://www.w3.org/TR/filter-effects-1/#blurEquivalent>
    pub fn blur(amount: f32) -> Self {
        Self::preset(Preset::Blur(ff32!(amount)), |ctx| {
            ctx.gaussian_blur().std_deviation(amount).finish();
        })
    }
}
