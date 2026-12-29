use super::primitives;
use crate::case::Case;
use decal::prelude::*;

pub fn cases() -> Vec<Case> {
    [contexts(), regions(), colors(), combinations(), shapes()]
        .into_iter()
        .flatten()
        .collect()
}

/// Every primitive with only its required properties.
fn contexts() -> Vec<Case> {
    cases!(primitives {
        FilterContext::flood: |ctx| { ctx.flood(); }, [{ "type": "flood" }];
        FilterContext::image: |ctx| { ctx.image("a.png"); },
            [{ "type": "image", "href": "a.png" }];
        FilterContext::gaussian_blur: |ctx| { ctx.gaussian_blur(None); },
            [{ "type": "gaussian_blur" }];
        FilterContext::turbulence: |ctx| { ctx.turbulence(); },
            [{ "type": "turbulence" }];
        FilterContext::color_matrix: |ctx| { ctx.color_matrix(None); },
            [{ "type": "color_matrix" }];
        FilterContext::component_transfer: |ctx| { ctx.component_transfer(None); },
            [{ "type": "component_transfer" }];
        FilterContext::displacement_map: |ctx| { ctx.displacement_map(None, None); },
            [{ "type": "displacement_map" }];
        FilterContext::composite: |ctx| { ctx.composite(None, None); }, [{ "type": "composite" }];
        FilterContext::blend: |ctx| { ctx.blend(None, None); }, [{ "type": "blend" }];
        FilterContext::merge: |ctx| { ctx.merge(Vec::<FilterInput>::new()); },
            [{ "type": "merge" }] => [{ "type": "merge", "inputs": [] }];
        FilterContext::specular_lighting:
            |ctx| { ctx.specular_lighting(None, LightSource::point_light(1.0, 2.0, 3.0)); },
            [{
                "type": "specular_lighting",
                "light_source": { "point_light": { "x": 1, "y": 2, "z": 3 } },
            }];
        FilterContext::diffuse_lighting:
            |ctx| { ctx.diffuse_lighting(None, LightSource::point_light(1.0, 2.0, 3.0)); },
            [{
                "type": "diffuse_lighting",
                "light_source": { "point_light": { "x": 1, "y": 2, "z": 3 } },
            }];
        FilterContext::convolve_matrix:
            |ctx| { ctx.convolve_matrix(None, vec![1.0, 0.0, 0.5, 1.0]).order(2); },
            [{ "type": "convolve_matrix", "kernel_matrix": [1, 0, 0.5, 1], "order": 2 }];
        FilterContext::drop_shadow: |ctx| { ctx.drop_shadow(None); },
            [{ "type": "drop_shadow" }];
        FilterContext::morphology: |ctx| { ctx.morphology(None); },
            [{ "type": "morphology" }];
        FilterContext::offset: |ctx| { ctx.offset(None); }, [{ "type": "offset" }];
        FilterContext::tile: |ctx| { ctx.tile(None); }, [{ "type": "tile" }];
        FilterRegionConfig::x: |ctx| { ctx.flood().x(1); },
            [{ "type": "flood", "x": 1 }];
        FilterRegionConfig::y: |ctx| { ctx.flood().y(1); },
            [{ "type": "flood", "y": 1 }];
        FilterRegionConfig::width: |ctx| { ctx.flood().width(pct(50)); },
            [{ "type": "flood", "width": "50%" }];
        FilterRegionConfig::height: |ctx| { ctx.flood().height(1); },
            [{ "type": "flood", "height": 1 }];
    })
}

/// Every primitive has a region and a result.
fn regions() -> Vec<Case> {
    let light = LightSource::distant_light(0.0, 0.0);

    cases!(primitives {
        FilterRegionConfig::x: |ctx| { ctx.flood().x(1).y(2).width(3).height(4); },
            [{ "type": "flood", "x": 1, "y": 2, "width": 3, "height": 4, "result": "a" }]
            => [{ "type": "flood", "x": 1, "y": 2, "width": 3, "height": 4 }];
        FilterRegionConfig::x: |ctx| { ctx.image("a.png").x(1).y(2).width(3).height(4); },
            [{
                "type": "image", "href": "a.png",
                "x": 1, "y": 2, "width": 3, "height": 4,
                "result": "a",
            }]
            => [{ "type": "image", "href": "a.png", "x": 1, "y": 2, "width": 3, "height": 4 }];
        FilterRegionConfig::x: |ctx| { ctx.gaussian_blur(None).x(1).y(2).width(3).height(4); },
            [{ "type": "gaussian_blur", "x": 1, "y": 2, "width": 3, "height": 4, "result": "a" }]
            => [{ "type": "gaussian_blur", "x": 1, "y": 2, "width": 3, "height": 4 }];
        FilterRegionConfig::x: |ctx| { ctx.turbulence().x(1).y(2).width(3).height(4); },
            [{ "type": "turbulence", "x": 1, "y": 2, "width": 3, "height": 4, "result": "a" }]
            => [{ "type": "turbulence", "x": 1, "y": 2, "width": 3, "height": 4 }];
        FilterRegionConfig::x: |ctx| { ctx.color_matrix(None).x(1).y(2).width(3).height(4); },
            [{ "type": "color_matrix", "x": 1, "y": 2, "width": 3, "height": 4, "result": "a" }]
            => [{ "type": "color_matrix", "x": 1, "y": 2, "width": 3, "height": 4 }];
        FilterRegionConfig::x:
            |ctx| { ctx.component_transfer(None).x(1).y(2).width(3).height(4); },
            [{
                "type": "component_transfer",
                "x": 1, "y": 2, "width": 3, "height": 4,
                "result": "a",
            }]
            => [{ "type": "component_transfer", "x": 1, "y": 2, "width": 3, "height": 4 }];
        FilterRegionConfig::x:
            |ctx| { ctx.displacement_map(None, None).x(1).y(2).width(3).height(4); },
            [{ "type": "displacement_map", "x": 1, "y": 2, "width": 3, "height": 4, "result": "a" }]
            => [{ "type": "displacement_map", "x": 1, "y": 2, "width": 3, "height": 4 }];
        FilterRegionConfig::x: |ctx| { ctx.composite(None, None).x(1).y(2).width(3).height(4); },
            [{ "type": "composite", "x": 1, "y": 2, "width": 3, "height": 4, "result": "a" }]
            => [{ "type": "composite", "x": 1, "y": 2, "width": 3, "height": 4 }];
        FilterRegionConfig::x: |ctx| { ctx.blend(None, None).x(1).y(2).width(3).height(4); },
            [{ "type": "blend", "x": 1, "y": 2, "width": 3, "height": 4, "result": "a" }]
            => [{ "type": "blend", "x": 1, "y": 2, "width": 3, "height": 4 }];
        FilterRegionConfig::x: |ctx| { ctx.merge(Vec::<FilterInput>::new()).x(1).y(2).width(3).height(4); },
            [{
                "type": "merge", "inputs": [],
                "x": 1, "y": 2, "width": 3, "height": 4,
                "result": "a",
            }]
            => [{ "type": "merge", "inputs": [], "x": 1, "y": 2, "width": 3, "height": 4 }];
        FilterRegionConfig::x:
            |ctx| { ctx.specular_lighting(None, light).x(1).y(2).width(3).height(4); },
            [{
                "type": "specular_lighting", "light_source": { "distant_light": { "azimuth": 0, "elevation": 0 } },
                "x": 1, "y": 2, "width": 3, "height": 4,
                "result": "a",
            }]
            => [{
                "type": "specular_lighting", "light_source": { "distant_light": { "azimuth": 0, "elevation": 0 } },
                "x": 1, "y": 2, "width": 3, "height": 4,
            }];
        FilterRegionConfig::x:
            |ctx| { ctx.diffuse_lighting(None, light).x(1).y(2).width(3).height(4); },
            [{
                "type": "diffuse_lighting", "light_source": { "distant_light": { "azimuth": 0, "elevation": 0 } },
                "x": 1, "y": 2, "width": 3, "height": 4,
                "result": "a",
            }]
            => [{
                "type": "diffuse_lighting", "light_source": { "distant_light": { "azimuth": 0, "elevation": 0 } },
                "x": 1, "y": 2, "width": 3, "height": 4,
            }];
        FilterRegionConfig::x:
            |ctx| { ctx.convolve_matrix(None, vec![]).x(1).y(2).width(3).height(4); },
            [{
                "type": "convolve_matrix", "kernel_matrix": [],
                "x": 1, "y": 2, "width": 3, "height": 4,
                "result": "a",
            }]
            => [{
                "type": "convolve_matrix", "kernel_matrix": [],
                "x": 1, "y": 2, "width": 3, "height": 4,
            }];
        FilterRegionConfig::x: |ctx| { ctx.drop_shadow(None).x(1).y(2).width(3).height(4); },
            [{ "type": "drop_shadow", "x": 1, "y": 2, "width": 3, "height": 4, "result": "a" }]
            => [{ "type": "drop_shadow", "x": 1, "y": 2, "width": 3, "height": 4 }];
        FilterRegionConfig::x: |ctx| { ctx.morphology(None).x(1).y(2).width(3).height(4); },
            [{ "type": "morphology", "x": 1, "y": 2, "width": 3, "height": 4, "result": "a" }]
            => [{ "type": "morphology", "x": 1, "y": 2, "width": 3, "height": 4 }];
        FilterRegionConfig::x: |ctx| { ctx.offset(None).x(1).y(2).width(3).height(4); },
            [{ "type": "offset", "x": 1, "y": 2, "width": 3, "height": 4, "result": "a" }]
            => [{ "type": "offset", "x": 1, "y": 2, "width": 3, "height": 4 }];
        FilterRegionConfig::x: |ctx| { ctx.tile(None).x(1).y(2).width(3).height(4); },
            [{ "type": "tile", "x": 1, "y": 2, "width": 3, "height": 4, "result": "a" }]
            => [{ "type": "tile", "x": 1, "y": 2, "width": 3, "height": 4 }];
    })
}

/// Primitives that make or change colors.
fn colors() -> Vec<Case> {
    cases!(primitives {
        filter_primitives::Flood::color: |ctx| { ctx.flood().color(rgb(0xff0000)); },
            [{ "type": "flood", "color": "#ff0000" }];
        filter_primitives::Flood::opacity: |ctx| { ctx.flood().opacity(0.5); },
            [{ "type": "flood", "opacity": 0.5 }];

        filter_primitives::Image::cross_origin:
            |ctx| { ctx.image("a.png").cross_origin(CrossOrigin::Anonymous); },
            [{ "type": "image", "href": "a.png", "cross_origin": "anonymous" }];
        filter_primitives::Image::preserve_aspect_ratio:
            |ctx| {
                ctx.image("a.png")
                    .preserve_aspect_ratio(PreserveAspectRatio::new().align_none());
            },
            [{ "type": "image", "href": "a.png", "preserve_aspect_ratio": "align_none" }];

        filter_primitives::Turbulence::base_freq: |ctx| { ctx.turbulence().base_freq((0.05, 0.1)); },
            [{ "type": "turbulence", "base_freq": [0.05, 0.1] }];
        filter_primitives::Turbulence::num_octaves: |ctx| { ctx.turbulence().num_octaves(3); },
            [{ "type": "turbulence", "num_octaves": 3 }];
        filter_primitives::Turbulence::seed: |ctx| { ctx.turbulence().seed(u64::MAX); },
            [{ "type": "turbulence", "seed": 18446744073709551615_u64 }];
        filter_primitives::Turbulence::kind:
            |ctx| { ctx.turbulence().kind(TurbulenceType::FractalNoise); },
            [{ "type": "turbulence", "kind": "fractal_noise" }];
        filter_primitives::Turbulence::fractal_noise: |ctx| { ctx.turbulence().fractal_noise(); },
            [{ "type": "turbulence", "kind": "fractal_noise" }];
        filter_primitives::Turbulence::color_interpolation:
            |ctx| { ctx.turbulence().color_interpolation(ColorInterpolation::SRgb); },
            [{ "type": "turbulence", "color_interpolation": "srgb" }];

        FilterContext::color_matrix:
            |ctx| { ctx.color_matrix(ctx.source_alpha()); },
            [{ "type": "color_matrix", "input": "source_alpha" }];
        filter_primitives::ColorMatrix::matrix:
            |ctx| {
                ctx.color_matrix(None)
                    .matrix([
                        [0.5, 0.0, 0.0, 0.0, 0.1],
                        [0.0, 0.5, 0.0, 0.0, 0.2],
                        [0.0, 0.0, 0.5, 0.0, 0.3],
                        [0.0, 0.0, 0.0, 1.0, 0.0],
                    ]);
            },
            [{
                "type": "color_matrix",
                "matrix": [
                    [0.5, 0, 0, 0, 0.1],
                    [0, 0.5, 0, 0, 0.2],
                    [0, 0, 0.5, 0, 0.3],
                    [0, 0, 0, 1, 0],
                ],
            }];
        filter_primitives::ColorMatrix::saturate: |ctx| { ctx.color_matrix(None).saturate(0.5); },
            [{ "type": "color_matrix", "saturate": 0.5 }];
        filter_primitives::ColorMatrix::hue_rotate: |ctx| { ctx.color_matrix(None).hue_rotate(90.0); },
            [{ "type": "color_matrix", "hue_rotate": 90 }];
        filter_primitives::ColorMatrix::luminance_to_alpha:
            |ctx| { ctx.color_matrix(None).luminance_to_alpha(); },
            [{ "type": "color_matrix", "matrix": "luminance_to_alpha" }];
        filter_primitives::ColorMatrix::identity: |ctx| { ctx.color_matrix(None).identity(); },
            [{ "type": "color_matrix", "matrix": "identity" }] => [{ "type": "color_matrix" }];
        filter_primitives::ColorMatrix::color_interpolation:
            |ctx| { ctx.color_matrix(None).color_interpolation(ColorInterpolation::SRgb); },
            [{ "type": "color_matrix", "color_interpolation": "srgb" }];

        FilterContext::component_transfer:
            |ctx| { ctx.component_transfer(ctx.source_alpha()); },
            [{ "type": "component_transfer", "input": "source_alpha" }];
        filter_primitives::ComponentTransfer::func_r:
            |ctx| { ctx.component_transfer(None).func_r(TransferFunction::linear(2.0, 0.0)); },
            [{ "type": "component_transfer", "func_r": { "linear": { "slope": 2, "intercept": 0 } } }];
        filter_primitives::ComponentTransfer::func_g:
            |ctx| { ctx.component_transfer(None).func_g(TransferFunction::linear(2.0, 0.0)); },
            [{ "type": "component_transfer", "func_g": { "linear": { "slope": 2, "intercept": 0 } } }];
        filter_primitives::ComponentTransfer::func_b:
            |ctx| { ctx.component_transfer(None).func_b(TransferFunction::linear(2.0, 0.0)); },
            [{ "type": "component_transfer", "func_b": { "linear": { "slope": 2, "intercept": 0 } } }];
        filter_primitives::ComponentTransfer::func_a:
            |ctx| { ctx.component_transfer(None).func_a(TransferFunction::linear(2.0, 0.0)); },
            [{ "type": "component_transfer", "func_a": { "linear": { "slope": 2, "intercept": 0 } } }];
        filter_primitives::ComponentTransfer::color_interpolation:
            |ctx| {
                ctx.component_transfer(None).color_interpolation(ColorInterpolation::SRgb);
            },
            [{ "type": "component_transfer", "color_interpolation": "srgb" }];
    })
}

/// Primitives with more than one input.
fn combinations() -> Vec<Case> {
    cases!(primitives {
        FilterContext::blend: |ctx| { ctx.blend(ctx.source_graphic(), None); },
            [{ "type": "blend", "input": "source_graphic" }];
        FilterContext::blend: |ctx| { ctx.blend(None, ctx.source_alpha()); },
            [{ "type": "blend", "input2": "source_alpha" }];
        filter_primitives::Blend::mode: |ctx| { ctx.blend(None, None).mode(BlendMode::Screen); },
            [{ "type": "blend", "mode": "screen" }];
        filter_primitives::Blend::color_interpolation:
            |ctx| { ctx.blend(None, None).color_interpolation(ColorInterpolation::SRgb); },
            [{ "type": "blend", "color_interpolation": "srgb" }];

        FilterContext::composite:
            |ctx| { ctx.composite(ctx.source_graphic(), None); },
            [{ "type": "composite", "input": "source_graphic" }];
        FilterContext::composite: |ctx| { ctx.composite(None, ctx.source_alpha()); },
            [{ "type": "composite", "input2": "source_alpha" }];
        filter_primitives::Composite::operator: |ctx| { ctx.composite(None, None).operator(CompositeOperator::Xor); },
            [{ "type": "composite", "operator": "xor" }];
        filter_primitives::Composite::color_interpolation:
            |ctx| { ctx.composite(None, None).color_interpolation(ColorInterpolation::SRgb); },
            [{ "type": "composite", "color_interpolation": "srgb" }];

        FilterContext::displacement_map:
            |ctx| { ctx.displacement_map(ctx.source_graphic(), None); },
            [{ "type": "displacement_map", "input": "source_graphic" }];
        FilterContext::displacement_map:
            |ctx| { ctx.displacement_map(None, ctx.source_alpha()); },
            [{ "type": "displacement_map", "map": "source_alpha" }];
        filter_primitives::DisplacementMap::scale: |ctx| { ctx.displacement_map(None, None).scale(20.0); },
            [{ "type": "displacement_map", "scale": 20 }];
        filter_primitives::DisplacementMap::x_channel:
            |ctx| { ctx.displacement_map(None, None).x_channel(ChannelSelector::R); },
            [{ "type": "displacement_map", "x_channel": "r" }];
        filter_primitives::DisplacementMap::y_channel:
            |ctx| { ctx.displacement_map(None, None).y_channel(ChannelSelector::G); },
            [{ "type": "displacement_map", "y_channel": "g" }];
        filter_primitives::DisplacementMap::color_interpolation:
            |ctx| {
                ctx.displacement_map(None, None).color_interpolation(ColorInterpolation::SRgb);
            },
            [{ "type": "displacement_map", "color_interpolation": "srgb" }];

        FilterContext::merge:
            |ctx| {
                ctx.merge((ctx.source_alpha(), ctx.source_graphic()));
            },
            [{ "type": "merge", "inputs": ["source_alpha", "source_graphic"] }];
        FilterContext::merge:
            |ctx| {
                let flood = ctx.flood();
                let shifted = ctx.offset(ctx.source_graphic()).dx(4.0);
                ctx.merge((shifted, flood));
            },
            [
                { "type": "flood", "result": "background" },
                { "type": "offset", "input": "source_graphic", "dx": 4, "result": "shifted" },
                { "type": "merge", "inputs": ["shifted", "background"] },
            ]
            => [
                { "type": "flood", "result": "result-1" },
                { "type": "offset", "input": "source_graphic", "dx": 4, "result": "result-2" },
                { "type": "merge", "inputs": ["result-2", "result-1"] },
            ];
        filter_primitives::Merge::color_interpolation:
            |ctx| { ctx.merge(Vec::<FilterInput>::new()).color_interpolation(ColorInterpolation::SRgb); },
            [{ "type": "merge", "inputs": [], "color_interpolation": "srgb" }];
    })
}

/// Primitives that move / blur / change the shape of their input.
fn shapes() -> Vec<Case> {
    cases!(primitives {
        FilterContext::gaussian_blur:
            |ctx| { ctx.gaussian_blur(ctx.source_alpha()); },
            [{ "type": "gaussian_blur", "input": "source_alpha" }];
        filter_primitives::GaussianBlur::std_deviation: |ctx| { ctx.gaussian_blur(None).std_deviation(4.0); },
            [{ "type": "gaussian_blur", "std_deviation": 4 }];
        filter_primitives::GaussianBlur::std_deviation:
            |ctx| { ctx.gaussian_blur(None).std_deviation((4.0, 0.0)); },
            [{ "type": "gaussian_blur", "std_deviation": [4, 0] }];
        filter_primitives::GaussianBlur::edge_mode: |ctx| { ctx.gaussian_blur(None).edge_mode(EdgeMode::Wrap); },
            [{ "type": "gaussian_blur", "edge_mode": "wrap" }];
        filter_primitives::GaussianBlur::color_interpolation:
            |ctx| { ctx.gaussian_blur(None).color_interpolation(ColorInterpolation::SRgb); },
            [{ "type": "gaussian_blur", "color_interpolation": "srgb" }];

        FilterContext::convolve_matrix:
            |ctx| { ctx.convolve_matrix(ctx.source_alpha(), vec![]); },
            [{ "type": "convolve_matrix", "kernel_matrix": [], "input": "source_alpha" }];
        filter_primitives::ConvolveMatrix::order: |ctx| { ctx.convolve_matrix(None, vec![]).order((3, 1)); },
            [{ "type": "convolve_matrix", "kernel_matrix": [], "order": [3, 1] }];
        filter_primitives::ConvolveMatrix::divisor: |ctx| { ctx.convolve_matrix(None, vec![]).divisor(2.0); },
            [{ "type": "convolve_matrix", "kernel_matrix": [], "divisor": 2 }];
        filter_primitives::ConvolveMatrix::bias: |ctx| { ctx.convolve_matrix(None, vec![]).bias(0.5); },
            [{ "type": "convolve_matrix", "kernel_matrix": [], "bias": 0.5 }];
        filter_primitives::ConvolveMatrix::target_x: |ctx| { ctx.convolve_matrix(None, vec![]).target_x(1); },
            [{ "type": "convolve_matrix", "kernel_matrix": [], "target_x": 1 }];
        filter_primitives::ConvolveMatrix::target_y: |ctx| { ctx.convolve_matrix(None, vec![]).target_y(0); },
            [{ "type": "convolve_matrix", "kernel_matrix": [], "target_y": 0 }];
        filter_primitives::ConvolveMatrix::edge_mode:
            |ctx| { ctx.convolve_matrix(None, vec![]).edge_mode(EdgeMode::None); },
            [{ "type": "convolve_matrix", "kernel_matrix": [], "edge_mode": "none" }];
        filter_primitives::ConvolveMatrix::preserve_alpha:
            |ctx| { ctx.convolve_matrix(None, vec![]).preserve_alpha(true); },
            [{ "type": "convolve_matrix", "kernel_matrix": [], "preserve_alpha": true }];
        filter_primitives::ConvolveMatrix::color_interpolation:
            |ctx| {
                ctx.convolve_matrix(None, vec![]).color_interpolation(ColorInterpolation::SRgb);
            },
            [{ "type": "convolve_matrix", "kernel_matrix": [], "color_interpolation": "srgb" }];

        FilterContext::drop_shadow: |ctx| { ctx.drop_shadow(ctx.source_alpha()); },
            [{ "type": "drop_shadow", "input": "source_alpha" }];
        filter_primitives::DropShadow::dx: |ctx| { ctx.drop_shadow(None).dx(4.0); },
            [{ "type": "drop_shadow", "dx": 4 }];
        filter_primitives::DropShadow::dy: |ctx| { ctx.drop_shadow(None).dy(4.0); },
            [{ "type": "drop_shadow", "dy": 4 }];
        filter_primitives::DropShadow::std_deviation: |ctx| { ctx.drop_shadow(None).std_deviation((1.0, 2.0)); },
            [{ "type": "drop_shadow", "std_deviation": [1, 2] }];
        filter_primitives::DropShadow::flood_color: |ctx| { ctx.drop_shadow(None).flood_color(rgb(0xff0000)); },
            [{ "type": "drop_shadow", "flood_color": "#ff0000" }];
        filter_primitives::DropShadow::flood_opacity: |ctx| { ctx.drop_shadow(None).flood_opacity(0.5); },
            [{ "type": "drop_shadow", "flood_opacity": 0.5 }];
        filter_primitives::DropShadow::color_interpolation:
            |ctx| { ctx.drop_shadow(None).color_interpolation(ColorInterpolation::SRgb); },
            [{ "type": "drop_shadow", "color_interpolation": "srgb" }];

        FilterContext::morphology: |ctx| { ctx.morphology(ctx.source_alpha()); },
            [{ "type": "morphology", "input": "source_alpha" }];
        filter_primitives::Morphology::operator:
            |ctx| { ctx.morphology(None).operator(MorphologyOperator::Dilate); },
            [{ "type": "morphology", "operator": "dilate" }];
        filter_primitives::Morphology::radius: |ctx| { ctx.morphology(None).radius((1.0, 2.0)); },
            [{ "type": "morphology", "radius": [1, 2] }];
        filter_primitives::Morphology::color_interpolation:
            |ctx| { ctx.morphology(None).color_interpolation(ColorInterpolation::SRgb); },
            [{ "type": "morphology", "color_interpolation": "srgb" }];

        FilterContext::offset: |ctx| { ctx.offset(ctx.source_alpha()); },
            [{ "type": "offset", "input": "source_alpha" }];
        filter_primitives::Offset::dx: |ctx| { ctx.offset(None).dx(4.0); }, [{ "type": "offset", "dx": 4 }];
        filter_primitives::Offset::dy: |ctx| { ctx.offset(None).dy(4.0); }, [{ "type": "offset", "dy": 4 }];

        FilterContext::tile: |ctx| { ctx.tile(ctx.source_alpha()); },
            [{ "type": "tile", "input": "source_alpha" }];
    })
}
