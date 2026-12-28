use crate::{
    filters::{
        Filter,
        presets::Preset,
        primitives::TransferFunction,
    },
    macros::ff32,
};

impl Filter {
    /// Creates an invert color filter effect with the specified intensity.
    ///
    /// `0.0` leaves the image unchanged and `1.0` fully inverts the colors.
    ///
    /// # Reference
    ///
    /// <https://www.w3.org/TR/filter-effects-1/#invertEquivalent>
    pub fn invert(amount: f32) -> Self {
        let amount = ff32!(amount);
        let a = amount.get().clamp(0.0, 1.0);
        let ia = 1.0 - a;

        Self::preset(Preset::Invert(amount), |ctx| {
            ctx.component_transfer()
                .func_rgb(TransferFunction::table(vec![a, ia]))
                .finish();
        })
    }
}
