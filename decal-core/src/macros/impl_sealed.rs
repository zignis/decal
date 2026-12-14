/// Implements [`Sealed`] for a builder that stores its state in a `data:
/// NodeData` field.
///
/// [`Sealed`]: crate::capabilities::Sealed
macro_rules! impl_sealed {
    ($node:ty) => {
        #[allow(private_interfaces)]
        impl crate::capabilities::Sealed for $node {
            fn data(&self) -> &crate::builders::NodeData {
                &self.data
            }

            fn data_mut(&mut self) -> &mut crate::builders::NodeData {
                &mut self.data
            }
        }
    };
}

pub(crate) use impl_sealed;
