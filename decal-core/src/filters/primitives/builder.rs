use crate::{
    filters::{
        FilterRegion,
        FilterRegionConfig,
        HasFilterRegion,
        context::FilterContext,
        primitives::Variant,
    },
    primitives::FilterInput,
};
use std::marker::PhantomData;

/// Sets the properties of a primitive in a [`FilterContext`].
///
/// The builder is also the result of the primitive and can be passed as an
/// input to the primitives after it.
#[derive(Debug)]
pub struct PrimitiveBuilder<T> {
    ctx: FilterContext,
    /// Position of the primitive in the filter.
    idx: usize,
    kind: PhantomData<T>,
}

impl<T> PrimitiveBuilder<T> {
    pub(crate) fn new(ctx: FilterContext, idx: usize) -> Self {
        Self {
            ctx,
            idx,
            kind: PhantomData,
        }
    }

    /// Changes the primitive.
    pub(crate) fn set<F>(self, change: F) -> Self
    where
        T: Variant,
        F: FnOnce(&mut T),
    {
        if let Some(primitive) = self.ctx.0.borrow_mut().get_mut(self.idx)
            && let Some(primitive) = T::from_primitive(primitive)
        {
            change(primitive);
        }

        self
    }
}

impl<T> HasFilterRegion for PrimitiveBuilder<T> {
    fn set_region<F>(self, change: F) -> Self
    where
        F: FnOnce(&mut FilterRegion),
    {
        if let Some(primitive) = self.ctx.0.borrow_mut().get_mut(self.idx) {
            change(primitive.region_mut());
        }

        self
    }
}

impl<T> FilterRegionConfig for PrimitiveBuilder<T> {}

impl<T> From<&PrimitiveBuilder<T>> for FilterInput {
    fn from(primitive: &PrimitiveBuilder<T>) -> Self {
        Self::result(primitive.idx)
    }
}

impl<T> From<PrimitiveBuilder<T>> for FilterInput {
    fn from(primitive: PrimitiveBuilder<T>) -> Self {
        Self::from(&primitive)
    }
}

impl<T> From<&PrimitiveBuilder<T>> for Option<FilterInput> {
    fn from(primitive: &PrimitiveBuilder<T>) -> Self {
        Some(primitive.into())
    }
}

impl<T> From<PrimitiveBuilder<T>> for Option<FilterInput> {
    fn from(primitive: PrimitiveBuilder<T>) -> Self {
        Some(primitive.into())
    }
}
