use crate::{
    filters::{
        FilterRegion,
        primitives::{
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
    },
    primitives::FilterInput,
};
use std::fmt::Formatter;

/// A type that is wrapped by a variant of [`FilterPrimitive`].
pub(crate) trait Variant {
    fn from_primitive(primitive: &mut FilterPrimitive) -> Option<&mut Self>;
}

/// Defines the filter primitives with the names of their inputs.
macro_rules! primitives {
    ($($name:ident [$($input:ident),*],)*) => {
        /// A step of a filter.
        #[derive(Debug, Hash, Eq, PartialEq, Clone)]
        pub(crate) enum FilterPrimitive {
            $(
                #[doc = concat!("The [`", stringify!($name), "`] filter primitive.")]
                $name($name),
            )*
        }

        $(
            impl From<$name> for FilterPrimitive {
                fn from(value: $name) -> Self {
                    Self::$name(value)
                }
            }

            impl Variant for $name {
                fn from_primitive(primitive: &mut FilterPrimitive) -> Option<&mut Self> {
                    match primitive {
                        FilterPrimitive::$name(primitive) => Some(primitive),
                        _ => None,
                    }
                }
            }
        )*

        impl FilterPrimitive {
            /// Writes the element with a name for its result.
            pub(crate) fn write_xml(
                &self,
                f: &mut Formatter<'_>,
                result: FilterInput,
            ) -> std::fmt::Result {
                match self {
                    $(Self::$name(primitive) => primitive.write_xml(f, result),)*
                }
            }

            pub(crate) fn region_mut(&mut self) -> &mut FilterRegion {
                match self {
                    $(Self::$name(primitive) => &mut primitive.region,)*
                }
            }

            /// Returns the inputs with their names. The inputs of a [`Merge`]
            /// have no name.
            #[cfg(feature = "serde")]
            pub(crate) fn inputs(&self) -> Vec<(&'static str, Option<FilterInput>)> {
                match self {
                    $(Self::$name(_primitive) => {
                        vec![$((stringify!($input), _primitive.$input)),*]
                    })*
                }
            }

            /// Returns the inputs with their names. The inputs of a [`Merge`]
            /// have no name.
            pub(crate) fn inputs_mut(
                &mut self,
            ) -> Vec<(&'static str, &mut Option<FilterInput>)> {
                match self {
                    $(Self::$name(_primitive) => {
                        vec![$((stringify!($input), &mut _primitive.$input)),*]
                    })*
                }
            }
        }
    };
}

primitives! {
    Flood [],
    Image [],
    GaussianBlur [input],
    Turbulence [],
    ColorMatrix [input],
    ComponentTransfer [input],
    DisplacementMap [input, map],
    Composite [input, input2],
    Blend [input, input2],
    Merge [],
    SpecularLighting [input],
    DiffuseLighting [input],
    ConvolveMatrix [input],
    DropShadow [input],
    Morphology [input],
    Offset [input],
    Tile [input],
}

impl FilterPrimitive {
    /// Moves the inputs of a primitive that is placed after `count` others.
    pub(crate) fn shift_inputs(&mut self, count: usize) {
        if let Self::Merge(merge) = self {
            for input in &mut merge.inputs {
                input.shift(count);
            }
        }

        for (_, input) in self.inputs_mut() {
            if let Some(input) = input {
                input.shift(count);
            }
        }
    }
}
