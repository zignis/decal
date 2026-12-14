use super::Drawable;
use crate::{
    attributes::{
        IntoEdges,
        IntoPair,
    },
    primitives::{
        IntoOptionalLength,
        LengthPercentage,
    },
};

macro_rules! impl_side {
    ($method:ident, $field:ident) => {
        #[doc = concat!("Sets the padding for the `", stringify!($field), "` side.")]
        fn $method<T>(mut self, value: T) -> Self
        where
            T: IntoOptionalLength<LengthPercentage>,
        {
            self.style_mut().padding.$field = value.into_optional_length().unwrap_or_default();
            self
        }
    };
}

/// Capability for configuring padding inside a node.
pub trait Padding: Drawable {
    /// Sets the padding for all four sides of the node. Accepts the shorthand
    /// forms described in [`IntoEdges`].
    fn padding<T>(mut self, value: T) -> Self
    where
        T: IntoEdges<LengthPercentage>,
    {
        self.style_mut().padding = value.into_edges().unwrap_or_default();
        self
    }

    /// Sets the horizontal padding for the left and right sides.
    fn padding_x<T>(mut self, value: T) -> Self
    where
        T: IntoPair<LengthPercentage>,
    {
        let (left, right) = value.into_pair().unwrap_or_default();
        self.style_mut().padding.left = left;
        self.style_mut().padding.right = right;
        self
    }

    /// Sets the vertical padding for the top and bottom sides.
    fn padding_y<T>(mut self, value: T) -> Self
    where
        T: IntoPair<LengthPercentage>,
    {
        let (top, bottom) = value.into_pair().unwrap_or_default();
        self.style_mut().padding.top = top;
        self.style_mut().padding.bottom = bottom;
        self
    }

    impl_side!(padding_top, top);
    impl_side!(padding_right, right);
    impl_side!(padding_bottom, bottom);
    impl_side!(padding_left, left);
}
