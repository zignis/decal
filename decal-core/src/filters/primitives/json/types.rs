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
    primitives::LightSource,
};
use serde::{
    de::MapAccess,
    ser::SerializeMap,
};

/// Lists the types of the filter primitives with their defaults.
macro_rules! primitives {
    ($($name:tt => $variant:ident($default:expr),)*) => {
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
                &$default,
                generator,
            )),*],
        }));
    };
}

primitives! {
    "flood" => Flood(Flood::default()),
    "image" => Image(Image::new("")),
    "gaussian_blur" => GaussianBlur(GaussianBlur::default()),
    "turbulence" => Turbulence(Turbulence::default()),
    "color_matrix" => ColorMatrix(ColorMatrix::default()),
    "component_transfer" => ComponentTransfer(ComponentTransfer::default()),
    "displacement_map" => DisplacementMap(DisplacementMap::default()),
    "composite" => Composite(Composite::default()),
    "blend" => Blend(Blend::default()),
    MERGE => Merge(Merge::default()),
    "specular_lighting" => SpecularLighting(SpecularLighting::new(None, no_light())),
    "diffuse_lighting" => DiffuseLighting(DiffuseLighting::new(None, no_light())),
    "convolve_matrix" => ConvolveMatrix(ConvolveMatrix::default()),
    "drop_shadow" => DropShadow(DropShadow::default()),
    "morphology" => Morphology(Morphology::default()),
    "offset" => Offset(Offset::default()),
    "tile" => Tile(Tile::default()),
}

/// Returns an empty light.
fn no_light() -> LightSource {
    LightSource::distant_light(0.0, 0.0)
}
