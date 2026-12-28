use crate::{
    macros::ff32,
    utils::ElementWriter,
};
use std::fmt::{
    Display,
    Formatter,
};
use strict_num::FiniteF32;

/// The focus of a spotlight that does not set it.
const DEFAULT_SPECULAR_EXPONENT: f32 = 1.0;

#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone)]
enum LightSourceInner {
    Distant {
        azimuth: FiniteF32,
        elevation: FiniteF32,
    },
    Point {
        x: FiniteF32,
        y: FiniteF32,
        z: FiniteF32,
    },
    Spot {
        x: FiniteF32,
        y: FiniteF32,
        z: FiniteF32,
        points_at_x: FiniteF32,
        points_at_y: FiniteF32,
        points_at_z: FiniteF32,
        specular_exponent: FiniteF32,
        limiting_cone_angle: Option<FiniteF32>,
    },
}

impl Display for LightSourceInner {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match *self {
            Self::Distant { azimuth, elevation } => ElementWriter::new(f, "feDistantLight")?
                .attrs([("azimuth", azimuth), ("elevation", elevation)])?
                .close(),
            Self::Point { x, y, z } => ElementWriter::new(f, "fePointLight")?
                .attrs([("x", x), ("y", y), ("z", z)])?
                .close(),
            Self::Spot {
                x,
                y,
                z,
                points_at_x,
                points_at_y,
                points_at_z,
                specular_exponent,
                limiting_cone_angle,
            } => ElementWriter::new(f, "feSpotLight")?
                .attrs([
                    ("x", x),
                    ("y", y),
                    ("z", z),
                    ("pointsAtX", points_at_x),
                    ("pointsAtY", points_at_y),
                    ("pointsAtZ", points_at_z),
                ])?
                .attr_if(
                    "specularExponent",
                    specular_exponent,
                    specular_exponent.get() != DEFAULT_SPECULAR_EXPONENT,
                )?
                .attr("limitingConeAngle", limiting_cone_angle)?
                .close(),
        }
    }
}

/// The light source used by [`DiffuseLighting`] and [`SpecularLighting`] filter
/// primitives.
///
/// [`DiffuseLighting`]: crate::filters::filter_primitives::DiffuseLighting
/// [`SpecularLighting`]: crate::filters::filter_primitives::SpecularLighting
#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(from = "json::LightSourceDef", into = "json::LightSourceDef")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct LightSource(LightSourceInner);

impl LightSource {
    /// Creates a distant light source with a fixed direction. Both angles are
    /// in degrees. `azimuth` is the direction in the `xy` plane and `elevation`
    /// is the angle above it.
    ///
    /// # Reference
    ///
    /// <https://drafts.csswg.org/filter-effects/#feDistantLightElement>
    pub fn distant_light(azimuth: f32, elevation: f32) -> Self {
        Self(LightSourceInner::Distant {
            azimuth: ff32!(azimuth),
            elevation: ff32!(elevation),
        })
    }

    /// Creates a point light source located at a specific position.
    ///
    /// # Reference
    ///
    /// <https://drafts.csswg.org/filter-effects/#fePointLightElement>
    pub fn point_light(x: f32, y: f32, z: f32) -> Self {
        Self(LightSourceInner::Point {
            x: ff32!(x),
            y: ff32!(y),
            z: ff32!(z),
        })
    }

    /// Creates a spotlight that emits light toward a specific target.
    ///
    /// - `specular_exponent` controls the focus of the light
    /// - `limiting_cone_angle` restricts the spread of its cone
    ///
    /// # Reference
    ///
    /// <https://drafts.csswg.org/filter-effects/#feSpotLightElement>
    pub fn spot_light(
        location: (f32, f32, f32),
        points_at: (f32, f32, f32),
        specular_exponent: Option<f32>,
        limiting_cone_angle: Option<f32>,
    ) -> Self {
        Self(LightSourceInner::Spot {
            x: ff32!(location.0),
            y: ff32!(location.1),
            z: ff32!(location.2),
            points_at_x: ff32!(points_at.0),
            points_at_y: ff32!(points_at.1),
            points_at_z: ff32!(points_at.2),
            specular_exponent: ff32!(specular_exponent.unwrap_or(DEFAULT_SPECULAR_EXPONENT)),
            limiting_cone_angle: limiting_cone_angle.map(|x| ff32!(x)),
        })
    }
}

impl Display for LightSource {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

#[cfg(feature = "serde")]
mod json {
    use super::{
        DEFAULT_SPECULAR_EXPONENT,
        LightSource,
        LightSourceInner,
    };
    use crate::json::{
        Number,
        Values,
    };
    use serde::{
        Deserialize,
        Serialize,
    };
    use strict_num::FiniteF32;

    /// A light for the lighting filters.
    #[derive(Serialize, Deserialize)]
    #[serde(
        rename = "LightSource",
        rename_all = "snake_case",
        deny_unknown_fields,
        expecting = "an object"
    )]
    #[cfg_attr(feature = "schemars", derive(schemars::JsonSchema), schemars(inline))]
    #[allow(clippy::enum_variant_names)] // names of the functions
    pub(super) enum LightSourceDef {
        /// A distant light. The angles are in degrees.
        DistantLight {
            /// The direction in the plane of the content.
            azimuth: Number<FiniteF32>,
            /// The angle above the plane of the content.
            elevation: Number<FiniteF32>,
        },
        /// A point light.
        PointLight {
            /// The x coordinate of the light.
            x: Number<FiniteF32>,
            /// The y coordinate of the light.
            y: Number<FiniteF32>,
            /// The height of the light above the content.
            z: Number<FiniteF32>,
        },
        /// A spotlight.
        SpotLight {
            /// The coordinates of the light.
            location: Values<Number<FiniteF32>, 3>,
            /// The coordinates of the point that the light shines at.
            points_at: Values<Number<FiniteF32>, 3>,
            /// How focused the light is.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            specular_exponent: Option<Number<FiniteF32>>,
            /// The angle in degrees that limits the cone of the light.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            limiting_cone_angle: Option<Number<FiniteF32>>,
        },
    }

    impl From<LightSourceDef> for LightSource {
        fn from(light: LightSourceDef) -> Self {
            let point =
                |Values([x, y, z]): Values<Number<FiniteF32>, 3>| (x.0.get(), y.0.get(), z.0.get());

            match light {
                LightSourceDef::DistantLight { azimuth, elevation } => {
                    Self::distant_light(azimuth.0.get(), elevation.0.get())
                }

                LightSourceDef::PointLight { x, y, z } => {
                    Self::point_light(x.0.get(), y.0.get(), z.0.get())
                }

                LightSourceDef::SpotLight {
                    location,
                    points_at,
                    specular_exponent,
                    limiting_cone_angle,
                } => Self::spot_light(
                    point(location),
                    point(points_at),
                    specular_exponent.map(|Number(exponent)| exponent.get()),
                    limiting_cone_angle.map(|Number(angle)| angle.get()),
                ),
            }
        }
    }

    impl From<LightSource> for LightSourceDef {
        fn from(light: LightSource) -> Self {
            match light.0 {
                LightSourceInner::Distant { azimuth, elevation } => Self::DistantLight {
                    azimuth: Number(azimuth),
                    elevation: Number(elevation),
                },

                LightSourceInner::Point { x, y, z } => Self::PointLight {
                    x: Number(x),
                    y: Number(y),
                    z: Number(z),
                },

                LightSourceInner::Spot {
                    x,
                    y,
                    z,
                    points_at_x,
                    points_at_y,
                    points_at_z,
                    specular_exponent,
                    limiting_cone_angle,
                } => Self::SpotLight {
                    location: Values([x, y, z].map(Number)),
                    points_at: Values([points_at_x, points_at_y, points_at_z].map(Number)),
                    specular_exponent: if specular_exponent.get() == DEFAULT_SPECULAR_EXPONENT {
                        None
                    } else {
                        Some(Number(specular_exponent))
                    },
                    limiting_cone_angle: limiting_cone_angle.map(Number),
                },
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::assert_xml;

    #[test]
    fn renders_distant_light() {
        assert_xml(
            LightSource::distant_light(45.0, 60.0).to_string(),
            r#"<feDistantLight azimuth="45" elevation="60" />"#,
        );
    }

    #[test]
    fn renders_point_light() {
        assert_xml(
            LightSource::point_light(1.0, 2.0, 3.0).to_string(),
            r#"<fePointLight x="1" y="2" z="3" />"#,
        );
    }

    #[test]
    fn renders_spot_light() {
        assert_xml(
            LightSource::spot_light((1.0, 2.0, 3.0), (4.0, 5.0, 6.0), None, None).to_string(),
            r#"<feSpotLight x="1" y="2" z="3" pointsAtX="4" pointsAtY="5" pointsAtZ="6" />"#,
        );

        assert_xml(
            LightSource::spot_light((1.0, 2.0, 3.0), (4.0, 5.0, 6.0), Some(1.5), Some(45.0))
                .to_string(),
            r#"<feSpotLight x="1" y="2" z="3" pointsAtX="4" pointsAtY="5" pointsAtZ="6" specularExponent="1.5" limitingConeAngle="45" />"#,
        );
    }
}
