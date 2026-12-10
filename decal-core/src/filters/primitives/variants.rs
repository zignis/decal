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
    paint::{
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

//

impl From<Flood> for FilterPrimitive {
    #[inline]
    fn from(value: Flood) -> Self {
        Self::Flood(value)
    }
}

impl From<Image> for FilterPrimitive {
    #[inline]
    fn from(value: Image) -> Self {
        Self::Image(value)
    }
}

impl From<GaussianBlur> for FilterPrimitive {
    #[inline]
    fn from(value: GaussianBlur) -> Self {
        Self::GaussianBlur(value)
    }
}

impl From<Turbulence> for FilterPrimitive {
    #[inline]
    fn from(value: Turbulence) -> Self {
        Self::Turbulence(value)
    }
}

impl From<ColorMatrix> for FilterPrimitive {
    #[inline]
    fn from(value: ColorMatrix) -> Self {
        Self::ColorMatrix(value)
    }
}

impl From<ComponentTransfer> for FilterPrimitive {
    #[inline]
    fn from(value: ComponentTransfer) -> Self {
        Self::ComponentTransfer(value)
    }
}

impl From<DisplacementMap> for FilterPrimitive {
    #[inline]
    fn from(value: DisplacementMap) -> Self {
        Self::DisplacementMap(value)
    }
}

impl From<Composite> for FilterPrimitive {
    #[inline]
    fn from(value: Composite) -> Self {
        Self::Composite(value)
    }
}

impl From<Blend> for FilterPrimitive {
    #[inline]
    fn from(value: Blend) -> Self {
        Self::Blend(value)
    }
}

impl From<Merge> for FilterPrimitive {
    #[inline]
    fn from(value: Merge) -> Self {
        Self::Merge(value)
    }
}

impl From<SpecularLighting> for FilterPrimitive {
    #[inline]
    fn from(value: SpecularLighting) -> Self {
        Self::SpecularLighting(value)
    }
}

impl From<DiffuseLighting> for FilterPrimitive {
    #[inline]
    fn from(value: DiffuseLighting) -> Self {
        Self::DiffuseLighting(value)
    }
}

impl From<ConvolveMatrix> for FilterPrimitive {
    #[inline]
    fn from(value: ConvolveMatrix) -> Self {
        Self::ConvolveMatrix(value)
    }
}

impl From<DropShadow> for FilterPrimitive {
    #[inline]
    fn from(value: DropShadow) -> Self {
        Self::DropShadow(value)
    }
}

impl From<Morphology> for FilterPrimitive {
    #[inline]
    fn from(value: Morphology) -> Self {
        Self::Morphology(value)
    }
}

impl From<Offset> for FilterPrimitive {
    #[inline]
    fn from(value: Offset) -> Self {
        Self::Offset(value)
    }
}

impl From<Tile> for FilterPrimitive {
    #[inline]
    fn from(value: Tile) -> Self {
        Self::Tile(value)
    }
}
