use crate::{
    filters::primitives::{
        Blend,
        ColorMatrix,
        ComponentTransfer,
        Composite,
        ConvolveMatrix,
        DiffuseLighting,
        DisplacementMap,
        DropShadow,
        Flood,
        GaussianBlur,
        Image,
        Merge,
        Morphology,
        Offset,
        SpecularLighting,
        Tile,
        Turbulence,
    },
    svg::{
        Iri,
        ResourceIri,
    },
};
use std::fmt::{
    Display,
    Formatter,
};

/// The filter primitive wrapper.
#[derive(Debug, Hash, Eq, PartialEq, Clone)]
#[non_exhaustive]
pub enum FilterPrimitive {
    /// The [`Flood`] filter primitive.
    Flood(Flood),
    /// The [`Image`] filter primitive.
    Image(Image),
    /// The [`GaussianBlur`] filter primitive.
    GaussianBlur(GaussianBlur),
    /// The [`Turbulence`] filter primitive.
    Turbulence(Turbulence),
    /// The [`ColorMatrix`] filter primitive.
    ColorMatrix(ColorMatrix),
    /// The [`ComponentTransfer`] filter primitive.
    ComponentTransfer(ComponentTransfer),
    /// The [`DisplacementMap`] filter primitive.
    DisplacementMap(DisplacementMap),
    /// The [`Composite`] filter primitive.
    Composite(Composite),
    /// The [`Blend`] filter primitive.
    Blend(Blend),
    /// The [`Merge`] filter primitive.
    Merge(Merge),
    /// The [`SpecularLighting`] filter primitive.
    SpecularLighting(SpecularLighting),
    /// The [`DiffuseLighting`] filter primitive.
    DiffuseLighting(DiffuseLighting),
    /// The [`ConvolveMatrix`] filter primitive.
    ConvolveMatrix(ConvolveMatrix),
    /// The [`DropShadow`] filter primitive.
    DropShadow(DropShadow),
    /// The [`Morphology`] filter primitive.
    Morphology(Morphology),
    /// The [`Offset`] filter primitive.
    Offset(Offset),
    /// The [`Tile`] filter primitive.
    Tile(Tile),
}

macro_rules! delegate_primitive {
    ($this:expr, $method:ident($($arg:expr),*)) => {
        match $this {
            Self::Flood(x) => x.$method($($arg),*),
            Self::Image(x) => x.$method($($arg),*),
            Self::GaussianBlur(x) => x.$method($($arg),*),
            Self::Turbulence(x) => x.$method($($arg),*),
            Self::ColorMatrix(x) => x.$method($($arg),*),
            Self::ComponentTransfer(x) => x.$method($($arg),*),
            Self::DisplacementMap(x) => x.$method($($arg),*),
            Self::Composite(x) => x.$method($($arg),*),
            Self::Blend(x) => x.$method($($arg),*),
            Self::Merge(x) => x.$method($($arg),*),
            Self::SpecularLighting(x) => x.$method($($arg),*),
            Self::DiffuseLighting(x) => x.$method($($arg),*),
            Self::ConvolveMatrix(x) => x.$method($($arg),*),
            Self::DropShadow(x) => x.$method($($arg),*),
            Self::Morphology(x) => x.$method($($arg),*),
            Self::Offset(x) => x.$method($($arg),*),
            Self::Tile(x) => x.$method($($arg),*),
        }
    };
}

impl Display for FilterPrimitive {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        delegate_primitive!(self, fmt(f))
    }
}

impl ResourceIri for FilterPrimitive {
    fn iri(&self) -> Iri {
        delegate_primitive!(self, iri())
    }
}

macro_rules! impl_from_primitive {
    ($($name:ident),* $(,)?) => {
        $(impl From<$name> for FilterPrimitive {
            fn from(value: $name) -> Self {
                Self::$name(value)
            }
        })*
    };
}

impl_from_primitive!(
    Flood,
    Image,
    GaussianBlur,
    Turbulence,
    ColorMatrix,
    ComponentTransfer,
    DisplacementMap,
    Composite,
    Blend,
    Merge,
    SpecularLighting,
    DiffuseLighting,
    ConvolveMatrix,
    DropShadow,
    Morphology,
    Offset,
    Tile,
);
