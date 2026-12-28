use crate::{
    filters::{
        Filter,
        presets::Preset,
        primitives::TransferFunction,
    },
    macros::ff32,
};

impl Filter {
    /// Creates a brightness filter effect with the specified multiplier.
    ///
    /// The multiplier is applied to each color channel.
    ///
    /// # Reference
    ///
    /// <https://www.w3.org/TR/filter-effects-1/#brightnessEquivalent>
    pub fn brightness(amount: f32) -> Self {
        Self::preset(Preset::Brightness(ff32!(amount, 1.0)), |ctx| {
            ctx.component_transfer()
                .func_rgb(TransferFunction::linear(amount, 0.0))
                .finish();
        })
    }
}
