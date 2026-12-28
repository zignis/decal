use crate::{
    filters::{
        Filter,
        presets::Preset,
    },
    macros::ff32,
};

impl Filter {
    /// Creates a saturation filter effect with the specified intensity.
    ///
    /// `0.0` fully desaturates the image and `1.0` leaves it unchanged.
    ///
    /// # Reference
    ///
    /// <https://www.w3.org/TR/filter-effects-1/#saturateEquivalent>
    pub fn saturate(amount: f32) -> Self {
        Self::preset(Preset::Saturate(ff32!(amount)), |ctx| {
            ctx.color_matrix().saturate(amount).finish();
        })
    }
}
