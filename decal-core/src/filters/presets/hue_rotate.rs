use crate::{
    filters::{
        Filter,
        presets::Preset,
    },
    macros::ff32,
};

impl Filter {
    /// Creates a hue rotation filter effect with the specified rotation angle.
    ///
    /// The angle is in degrees.
    ///
    /// # Reference
    ///
    /// <https://www.w3.org/TR/filter-effects-1/#huerotateEquivalent>
    pub fn hue_rotate(angle: f32) -> Self {
        Self::preset(Preset::HueRotate(ff32!(angle)), |ctx| {
            ctx.color_matrix().hue_rotate(angle).finish();
        })
    }
}
