use crate::{
    filters::{
        Filter,
        presets::Preset,
        primitives::TransferFunction,
    },
    macros::ff32,
};

impl Filter {
    /// Creates an opacity filter effect with the specified transparency level.
    ///
    /// `0.0` is fully transparent and `1.0` is fully opaque.
    ///
    /// # Reference
    ///
    /// <https://www.w3.org/TR/filter-effects-1/#opacityEquivalent>
    pub fn opacity(amount: f32) -> Self {
        Self::preset(Preset::Opacity(ff32!(amount)), |ctx| {
            ctx.component_transfer()
                .func_a(TransferFunction::table(vec![0.0, amount]))
                .finish();
        })
    }
}
