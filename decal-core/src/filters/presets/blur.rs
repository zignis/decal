use crate::filters::Filter;

impl Filter {
    /// Creates a gaussian blur filter effect with the specified standard
    /// deviation.
    ///
    /// # Reference
    ///
    /// <https://www.w3.org/TR/filter-effects-1/#blurEquivalent>
    pub fn blur(amount: f32) -> Self {
        let reach = 3.0 * amount;

        Self::preset(|ctx| {
            ctx.gaussian_blur().std_deviation(amount).finish();
        })
        .extent(reach, reach, reach, reach)
    }
}
