use crate::filters::{
    Filter,
    primitives::TransferFunction,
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
        Self::preset(|ctx| {
            ctx.component_transfer()
                .func_r(TransferFunction::linear(amount, 0.0))
                .func_g(TransferFunction::linear(amount, 0.0))
                .func_b(TransferFunction::linear(amount, 0.0))
                .finish();
        })
    }
}
