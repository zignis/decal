use super::Drawable;
use crate::filters::Filter;

/// Capability for applying filter effects to a node.
pub trait FilterEffects: Drawable {
    /// Sets a filter effect applied to the node.
    ///
    /// # Examples
    ///
    /// Applying a single filter to node.
    ///
    /// ```rust
    /// # use decal::prelude::*;
    ///
    /// let scene = decal! {
    ///     Text("hello")
    ///         .fx(Filter::invert(0.5))
    /// };
    /// ```
    ///
    /// Applying multiple filters to node.
    ///
    /// ```rust
    /// # use decal::prelude::*;
    ///
    /// let scene = decal! {
    ///     Text("hello")
    ///         .fx([Filter::blur(5.0), Filter::contrast(1.5)])
    /// };
    /// ```
    ///
    /// Using a custom [`Filter`] builder.
    ///
    /// ```rust
    /// # use decal::prelude::*;
    ///
    /// let scene = decal! {
    ///     Text("hello")
    ///         .fx(Filter::new(|ctx| {
    ///             ctx.gaussian_blur(ctx.source_graphic()).std_deviation(5.0);
    ///         }))
    /// };
    /// ```
    fn fx<T>(mut self, value: T) -> Self
    where
        T: Into<Filter>,
    {
        let filter = value.into();
        self.visual_mut().filter = filter.clone();
        self.add_resources(filter);
        self
    }

    /// Sets a filter effect applied to the content behind the node.
    ///
    /// # Note
    /// Primitive units relative to the bounding box are not supported.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use decal::prelude::*;
    ///
    /// let scene = decal! {
    ///     Block {
    ///         Block {}
    ///             .size(64)
    ///             .background(Color::rgba(255, 255, 255, 0.5))
    ///             .backdrop_fx(Filter::blur(8.0))
    ///     }
    ///         .padding(16)
    ///         .background(Color::rgb(65, 100, 220))
    /// };
    /// ```
    fn backdrop_fx<T>(mut self, value: T) -> Self
    where
        T: Into<Filter>,
    {
        self.visual_mut().backdrop_filter = value.into();
        self
    }
}
