use crate::{
    filters::{
        Filter,
        presets::Preset,
        primitives::TransferFunction,
    },
    macros::ff32,
};

impl Filter {
    /// Creates a contrast filter effect with the specified multiplier.
    ///
    /// # Reference
    ///
    /// <https://www.w3.org/TR/filter-effects-1/#contrastEquivalent>
    pub fn contrast(amount: f32) -> Self {
        let intercept = -(0.5 * amount) + 0.5;

        Self::preset(Preset::Contrast(ff32!(amount, 1.0)), |ctx| {
            ctx.component_transfer()
                .func_rgb(TransferFunction::linear(amount, intercept))
                .finish();
        })
    }
}
