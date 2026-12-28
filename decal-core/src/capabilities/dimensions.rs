use super::Drawable;
use crate::{
    attributes::IntoDimensions,
    layout::AUTO_SIZE,
    primitives::{
        IntoOptionalLength,
        Length,
    },
};

macro_rules! impl_dimension {
    ($method:ident, $taffy_method:ident, $taffy_field:ident) => {
        #[doc = concat!("Sets the `", stringify!($method), "` dimension of the node.")]
        fn $method<T>(mut self, value: T) -> Self
        where
            T: IntoOptionalLength,
        {
            self.style_mut().$taffy_method.$taffy_field =
                value.into_optional_length().unwrap_or(Length::auto());
            self
        }
    };
}

/// Capability for configuring size constraints on a node.
pub trait Dimensions: Drawable {
    /// Sets the explicit width and height of the node.
    fn size<T>(mut self, value: T) -> Self
    where
        T: IntoDimensions,
    {
        self.style_mut().size = value.into_dimensions().unwrap_or(AUTO_SIZE);
        self
    }

    /// Sets the minimum width and height constraints of the node.
    fn min_size<T>(mut self, value: T) -> Self
    where
        T: IntoDimensions,
    {
        self.style_mut().min_size = value.into_dimensions().unwrap_or(AUTO_SIZE);
        self
    }

    /// Sets the maximum width and height constraints of the node.
    fn max_size<T>(mut self, value: T) -> Self
    where
        T: IntoDimensions,
    {
        self.style_mut().max_size = value.into_dimensions().unwrap_or(AUTO_SIZE);
        self
    }

    impl_dimension!(width, size, width);
    impl_dimension!(height, size, height);

    impl_dimension!(min_width, min_size, width);
    impl_dimension!(min_height, min_size, height);

    impl_dimension!(max_width, max_size, width);
    impl_dimension!(max_height, max_size, height);
}
