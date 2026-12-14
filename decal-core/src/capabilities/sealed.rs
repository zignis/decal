pub(crate) mod private {
    use crate::{
        builders::NodeData,
        layout::{
            Appearance,
            LayoutStyle,
            Typography,
        },
        svg::IntoResources,
    };

    /// Provides capability traits access to the builder state and prevents
    /// crates other than decal from implementing them.
    ///
    /// <https://docs.rs/byteorder/1.5.0/src/byteorder/lib.rs.html#169>
    #[allow(private_interfaces)]
    pub trait Sealed {
        /// Returns the builder state.
        fn data(&self) -> &NodeData;

        /// Returns the builder state mutably.
        fn data_mut(&mut self) -> &mut NodeData;

        fn style(&self) -> &LayoutStyle {
            &self.data().style
        }

        fn style_mut(&mut self) -> &mut LayoutStyle {
            &mut self.data_mut().style
        }

        fn visual_mut(&mut self) -> &mut Appearance {
            &mut self.data_mut().visual
        }

        fn typography_mut(&mut self) -> &mut Typography {
            &mut self.data_mut().typography
        }

        /// Adds resources derived from the provided value to the node.
        #[allow(private_bounds)]
        fn add_resources<T>(&mut self, value: T)
        where
            T: IntoResources,
        {
            self.data_mut().resources.extend(value.into_resources());
        }
    }
}
