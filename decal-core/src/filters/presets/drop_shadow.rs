use crate::{
    filters::{
        Filter,
        presets::Preset,
    },
    macros::ff32,
    primitives::Color,
};

impl Filter {
    /// Creates a drop shadow filter effect with the specified offset, blur, and
    /// color.
    ///
    /// `dx` and `dy` offset the shadow and `blur_amount` is the standard
    /// deviation of its blur.
    ///
    /// # Reference
    ///
    /// <https://www.w3.org/TR/filter-effects-1/#dropshadowEquivalent>
    pub fn drop_shadow<T>(dx: f32, dy: f32, blur_amount: f32, color: T) -> Self
    where
        T: Into<Option<Color>>,
    {
        let color = color.into();
        let preset = Preset::DropShadow {
            dx: ff32!(dx),
            dy: ff32!(dy),
            blur_amount: ff32!(blur_amount),
            color,
        };

        Self::preset(preset, |ctx| {
            ctx.drop_shadow()
                .dx(dx)
                .dy(dy)
                .std_deviation(blur_amount)
                .flood_color(color)
                .finish();
        })
    }
}
