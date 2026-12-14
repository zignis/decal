use super::Drawable;
use crate::{
    attributes::{
        IntoEdges,
        IntoPair,
    },
    primitives::{
        IntoOptionalLength,
        Length,
    },
};

macro_rules! impl_side {
    ($method:ident, $field:ident) => {
        #[doc = concat!("Sets the margin for the `", stringify!($field), "` side.")]
        fn $method<T>(mut self, value: T) -> Self
        where
            T: IntoOptionalLength,
        {
            self.style_mut().margin.$field = value.into_optional_length().unwrap_or_default();
            self
        }
    };
}

/// Capability for configuring margin around a node.
pub trait Margin: Drawable {
    /// Sets the margin for all four sides of the node. Accepts the shorthand
    /// forms described in [`IntoEdges`].
    fn margin<T>(mut self, value: T) -> Self
    where
        T: IntoEdges<Length>,
    {
        self.style_mut().margin = value.into_edges().unwrap_or_default();
        self
    }

    /// Sets the horizontal margins for the left and right sides.
    fn margin_x<T>(mut self, value: T) -> Self
    where
        T: IntoPair<Length>,
    {
        let (left, right) = value.into_pair().unwrap_or_default();
        self.style_mut().margin.left = left;
        self.style_mut().margin.right = right;
        self
    }

    /// Sets the vertical margins for the top and bottom sides.
    fn margin_y<T>(mut self, value: T) -> Self
    where
        T: IntoPair<Length>,
    {
        let (top, bottom) = value.into_pair().unwrap_or_default();
        self.style_mut().margin.top = top;
        self.style_mut().margin.bottom = bottom;
        self
    }

    impl_side!(margin_top, top);
    impl_side!(margin_right, right);
    impl_side!(margin_bottom, bottom);
    impl_side!(margin_left, left);
}
