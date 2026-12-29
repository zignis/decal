use super::primitives;
use crate::case::Case;
use decal::prelude::*;

pub fn cases() -> Vec<Case> {
    cases!(primitives {
        FilterContext::specular_lighting:
            |ctx| {
                ctx.specular_lighting(ctx.source_alpha(), LightSource::distant_light(0.0, 0.0));
            },
            [{
                "type": "specular_lighting",
                "light_source": { "distant_light": { "azimuth": 0, "elevation": 0 } },
                "input": "source_alpha",
            }];
        filter_primitives::SpecularLighting::lighting_color:
            |ctx| {
                ctx.specular_lighting(None, LightSource::distant_light(0.0, 0.0))
                    .lighting_color(rgb(0xff0000));
            },
            [{
                "type": "specular_lighting",
                "light_source": { "distant_light": { "azimuth": 0, "elevation": 0 } },
                "lighting_color": "#ff0000",
            }];
        filter_primitives::SpecularLighting::surface_scale:
            |ctx| {
                ctx.specular_lighting(None, LightSource::distant_light(0.0, 0.0))
                    .surface_scale(2.0);
            },
            [{
                "type": "specular_lighting",
                "light_source": { "distant_light": { "azimuth": 0, "elevation": 0 } },
                "surface_scale": 2,
            }];
        filter_primitives::SpecularLighting::specular_constant:
            |ctx| {
                ctx.specular_lighting(None, LightSource::distant_light(0.0, 0.0))
                    .specular_constant(2.0);
            },
            [{
                "type": "specular_lighting",
                "light_source": { "distant_light": { "azimuth": 0, "elevation": 0 } },
                "specular_constant": 2,
            }];
        filter_primitives::SpecularLighting::specular_exponent:
            |ctx| {
                ctx.specular_lighting(None, LightSource::distant_light(0.0, 0.0))
                    .specular_exponent(20.0);
            },
            [{
                "type": "specular_lighting",
                "light_source": { "distant_light": { "azimuth": 0, "elevation": 0 } },
                "specular_exponent": 20,
            }];
        filter_primitives::SpecularLighting::kernel_unit_length:
            |ctx| {
                ctx.specular_lighting(None, LightSource::distant_light(0.0, 0.0))
                    .kernel_unit_length((1.0, 2.0));
            },
            [{
                "type": "specular_lighting",
                "light_source": { "distant_light": { "azimuth": 0, "elevation": 0 } },
                "kernel_unit_length": [1, 2],
            }];
        filter_primitives::SpecularLighting::color_interpolation:
            |ctx| {
                ctx.specular_lighting(None, LightSource::distant_light(0.0, 0.0))
                    .color_interpolation(ColorInterpolation::SRgb);
            },
            [{
                "type": "specular_lighting",
                "light_source": { "distant_light": { "azimuth": 0, "elevation": 0 } },
                "color_interpolation": "srgb",
            }];

        FilterContext::diffuse_lighting:
            |ctx| {
                ctx.diffuse_lighting(ctx.source_alpha(), LightSource::distant_light(0.0, 0.0));
            },
            [{
                "type": "diffuse_lighting",
                "light_source": { "distant_light": { "azimuth": 0, "elevation": 0 } },
                "input": "source_alpha",
            }];
        filter_primitives::DiffuseLighting::lighting_color:
            |ctx| {
                ctx.diffuse_lighting(None, LightSource::distant_light(0.0, 0.0))
                    .lighting_color(rgb(0xff0000));
            },
            [{
                "type": "diffuse_lighting",
                "light_source": { "distant_light": { "azimuth": 0, "elevation": 0 } },
                "lighting_color": "#ff0000",
            }];
        filter_primitives::DiffuseLighting::surface_scale:
            |ctx| {
                ctx.diffuse_lighting(None, LightSource::distant_light(0.0, 0.0))
                    .surface_scale(2.0);
            },
            [{
                "type": "diffuse_lighting",
                "light_source": { "distant_light": { "azimuth": 0, "elevation": 0 } },
                "surface_scale": 2,
            }];
        filter_primitives::DiffuseLighting::diffuse_constant:
            |ctx| {
                ctx.diffuse_lighting(None, LightSource::distant_light(0.0, 0.0))
                    .diffuse_constant(0.5);
            },
            [{
                "type": "diffuse_lighting",
                "light_source": { "distant_light": { "azimuth": 0, "elevation": 0 } },
                "diffuse_constant": 0.5,
            }];
        filter_primitives::DiffuseLighting::kernel_unit_length:
            |ctx| {
                ctx.diffuse_lighting(None, LightSource::distant_light(0.0, 0.0))
                    .kernel_unit_length(2.0);
            },
            [{
                "type": "diffuse_lighting",
                "light_source": { "distant_light": { "azimuth": 0, "elevation": 0 } },
                "kernel_unit_length": 2,
            }];
        filter_primitives::DiffuseLighting::color_interpolation:
            |ctx| {
                ctx.diffuse_lighting(None, LightSource::distant_light(0.0, 0.0))
                    .color_interpolation(ColorInterpolation::SRgb);
            },
            [{
                "type": "diffuse_lighting",
                "light_source": { "distant_light": { "azimuth": 0, "elevation": 0 } },
                "color_interpolation": "srgb",
            }];
    })
}
