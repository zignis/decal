use super::Drawable;
use crate::{
    attributes::IntoCornerRadius,
    primitives::{
        IntoOptionalLength,
        LengthPercentage,
    },
};

macro_rules! impl_corner {
    ($method:ident, $field:ident) => {
        #[doc = concat!("Sets the corner radius for the `", stringify!($field), "` corner.")]
        fn $method<T>(mut self, value: T) -> Self
        where
            T: IntoOptionalLength<LengthPercentage>,
        {
            self.visual_mut().corner_radius.$field =
                value.into_optional_length().unwrap_or_default();
            self
        }
    };
}

/// Capability for configuring corner radii on a node.
pub trait RoundedCorners: Drawable {
    /// Sets the corner radius for all four corners of the node.
    fn corner_radius<T>(mut self, value: T) -> Self
    where
        T: IntoCornerRadius,
    {
        self.visual_mut().corner_radius = value.into_corner_radius().unwrap_or_default();
        self
    }

    impl_corner!(corner_top_left_radius, top_left);
    impl_corner!(corner_top_right_radius, top_right);
    impl_corner!(corner_bottom_right_radius, bottom_right);
    impl_corner!(corner_bottom_left_radius, bottom_left);
}
