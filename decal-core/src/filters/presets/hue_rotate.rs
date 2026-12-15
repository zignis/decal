use crate::filters::Filter;

impl Filter {
    /// Creates a hue rotation filter effect with the specified rotation angle.
    ///
    /// The angle is in degrees.
    ///
    /// # Reference
    ///
    /// <https://www.w3.org/TR/filter-effects-1/#huerotateEquivalent>
    pub fn hue_rotate(angle: f32) -> Self {
        Self::preset(|ctx| {
            ctx.color_matrix().hue_rotate(angle).finish();
        })
    }
}
