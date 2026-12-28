use super::MERGE;
use crate::{
    filters::{
        FilterRegion,
        filter_primitives::*,
    },
    json::{
        Keys,
        Properties,
        schema::impl_schema,
    },
    primitives::{
        FilterInput,
        LightSource,
    },
};
use serde::{
    de::MapAccess,
    ser::SerializeMap,
};

/// Lists the types of the filter primitives with their defaults and the names
/// of their inputs.
macro_rules! primitives {
    ($($name:tt => $variant:ident($default:expr) [$($input:ident),*],)*) => {
        pub(super) const PRIMITIVE_TYPES: &[&str] = &[$($name),*];

        impl FilterPrimitive {
            /// Returns a new primitive of the given type.
            pub(super) fn from_name(name: &str) -> Option<Self> {
                match name {
                    $($name => Some(Self::$variant($default)),)*
                    _ => None,
                }
            }

            /// Returns the name of the type.
            pub(super) fn name(&self) -> &'static str {
                match self {
                    $(Self::$variant(_) => $name,)*
                }
            }

            /// Returns the inputs with their keys.
            pub(super) fn inputs(&self) -> Vec<(&'static str, Option<FilterInput>)> {
                match self {
                    $(Self::$variant(_primitive) => {
                        vec![$((stringify!($input), _primitive.$input)),*]
                    })*
                }
            }

            /// Returns an input with its key.
            pub(super) fn input_mut(
                &mut self,
                key: &str,
            ) -> Option<(&'static str, &mut Option<FilterInput>)> {
                match self {
                    $(Self::$variant(_primitive) => {
                        $(if key == stringify!($input) {
                            return Some((stringify!($input), &mut _primitive.$input));
                        })*
                    })*
                }

                None
            }

            /// Returns the keys without a default.
            pub(super) fn required(&self) -> &'static [&'static str] {
                match self {
                    $(Self::$variant(_) => <$variant as Properties>::REQUIRED,)*
                }
            }

            /// Reads a property that is not an input or the result.
            pub(super) fn read<'de, A>(
                &mut self,
                key: &str,
                object: &mut A,
                keys: &mut Keys,
            ) -> Result<bool, A::Error>
            where
                A: MapAccess<'de>,
            {
                match self {
                    $(Self::$variant(primitive) => Ok(primitive.read(key, object, keys)?
                        || primitive.region.read(key, object, keys)?),)*
                }
            }

            /// Writes the properties that are not an input or the result.
            pub(super) fn write<M>(&self, object: &mut M) -> Result<(), M::Error>
            where
                M: SerializeMap,
            {
                match self {
                    $(Self::$variant(primitive) => {
                        primitive.write(&$default, object)?;
                        primitive.region.write(&FilterRegion::default(), object)
                    })*
                }
            }
        }

        impl_schema!("FilterPrimitive" [] FilterPrimitive, |generator| json_schema!({
            "description": "A step of a custom filter.",
            "oneOf": [$(super::schema::primitive_schema(
                stringify!($variant),
                $name,
                &[$(stringify!($input)),*],
                &$default,
                generator,
            )),*],
        }));
    };
}

primitives! {
    "flood" => Flood(Flood::new()) [],
    "image" => Image(Image::new("")) [],
    "gaussian_blur" => GaussianBlur(GaussianBlur::new()) [input],
    "turbulence" => Turbulence(Turbulence::new()) [],
    "color_matrix" => ColorMatrix(ColorMatrix::new()) [input],
    "component_transfer" => ComponentTransfer(ComponentTransfer::new()) [input],
    "displacement_map" => DisplacementMap(DisplacementMap::new()) [input, map],
    "composite" => Composite(Composite::new()) [input, input2],
    "blend" => Blend(Blend::new()) [input, input2],
    MERGE => Merge(Merge::new()) [],
    "specular_lighting" => SpecularLighting(SpecularLighting::new(no_light())) [input],
    "diffuse_lighting" => DiffuseLighting(DiffuseLighting::new(no_light())) [input],
    "convolve_matrix" => ConvolveMatrix(ConvolveMatrix::new(Vec::new())) [input],
    "drop_shadow" => DropShadow(DropShadow::new()) [input],
    "morphology" => Morphology(Morphology::new()) [input],
    "offset" => Offset(Offset::new()) [input],
    "tile" => Tile(Tile::new()) [input],
}

/// Returns an empty light.
fn no_light() -> LightSource {
    LightSource::distant_light(0.0, 0.0)
}
