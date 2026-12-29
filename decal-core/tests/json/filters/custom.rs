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
        FilterContext::flood: |ctx| { ctx.flood().finish(); }, [{ "type": "flood" }];
        FilterContext::image: |ctx| { ctx.image("a.png").finish(); },
            [{ "type": "image", "href": "a.png" }];
        FilterContext::gaussian_blur: |ctx| { ctx.gaussian_blur().finish(); },
            [{ "type": "gaussian_blur" }];
        FilterContext::turbulence: |ctx| { ctx.turbulence().finish(); },
            [{ "type": "turbulence" }];
        FilterContext::color_matrix: |ctx| { ctx.color_matrix().finish(); },
            [{ "type": "color_matrix" }];
        FilterContext::component_transfer: |ctx| { ctx.component_transfer().finish(); },
            [{ "type": "component_transfer" }];
        FilterContext::displacement_map: |ctx| { ctx.displacement_map().finish(); },
            [{ "type": "displacement_map" }];
        FilterContext::composite: |ctx| { ctx.composite().finish(); }, [{ "type": "composite" }];
        FilterContext::blend: |ctx| { ctx.blend().finish(); }, [{ "type": "blend" }];
        FilterContext::merge: |ctx| { ctx.merge().finish(); },
            [{ "type": "merge" }] => [{ "type": "merge", "inputs": [] }];
        FilterContext::specular_lighting:
            |ctx| { ctx.specular_lighting(LightSource::point_light(1.0, 2.0, 3.0)).finish(); },
            [{
                "type": "specular_lighting",
                "light_source": { "point_light": { "x": 1, "y": 2, "z": 3 } },
            }];
        FilterContext::diffuse_lighting:
            |ctx| { ctx.diffuse_lighting(LightSource::point_light(1.0, 2.0, 3.0)).finish(); },
            [{
                "type": "diffuse_lighting",
                "light_source": { "point_light": { "x": 1, "y": 2, "z": 3 } },
            }];
        FilterContext::convolve_matrix:
            |ctx| { ctx.convolve_matrix(vec![1.0, 0.0, 0.5, 1.0]).order(2).finish(); },
            [{ "type": "convolve_matrix", "kernel_matrix": [1, 0, 0.5, 1], "order": 2 }];
        FilterContext::drop_shadow: |ctx| { ctx.drop_shadow().finish(); },
            [{ "type": "drop_shadow" }];
        FilterContext::morphology: |ctx| { ctx.morphology().finish(); },
            [{ "type": "morphology" }];
        FilterContext::offset: |ctx| { ctx.offset().finish(); }, [{ "type": "offset" }];
        FilterContext::tile: |ctx| { ctx.tile().finish(); }, [{ "type": "tile" }];
        PrimitiveBuilder::finish: |ctx| { ctx.tile().finish(); }, [{ "type": "tile" }];
        FilterRegionConfig::x: |ctx| { ctx.flood().x(1).finish(); },
            [{ "type": "flood", "x": 1 }];
        FilterRegionConfig::y: |ctx| { ctx.flood().y(1).finish(); },
            [{ "type": "flood", "y": 1 }];
        FilterRegionConfig::width: |ctx| { ctx.flood().width(pct(50)).finish(); },
            [{ "type": "flood", "width": "50%" }];
        FilterRegionConfig::height: |ctx| { ctx.flood().height(1).finish(); },
            [{ "type": "flood", "height": 1 }];
    })
}

/// Every primitive has a region and a result.
fn regions() -> Vec<Case> {
    let light = LightSource::distant_light(0.0, 0.0);

    cases!(primitives {
        FilterRegionConfig::x: |ctx| { ctx.flood().x(1).y(2).width(3).height(4).finish(); },
            [{ "type": "flood", "x": 1, "y": 2, "width": 3, "height": 4, "result": "a" }]
            => [{ "type": "flood", "x": 1, "y": 2, "width": 3, "height": 4 }];
        FilterRegionConfig::x: |ctx| { ctx.image("a.png").x(1).y(2).width(3).height(4).finish(); },
            [{
                "type": "image", "href": "a.png",
                "x": 1, "y": 2, "width": 3, "height": 4,
                "result": "a",
            }]
            => [{ "type": "image", "href": "a.png", "x": 1, "y": 2, "width": 3, "height": 4 }];
        FilterRegionConfig::x: |ctx| { ctx.gaussian_blur().x(1).y(2).width(3).height(4).finish(); },
            [{ "type": "gaussian_blur", "x": 1, "y": 2, "width": 3, "height": 4, "result": "a" }]
            => [{ "type": "gaussian_blur", "x": 1, "y": 2, "width": 3, "height": 4 }];
        FilterRegionConfig::x: |ctx| { ctx.turbulence().x(1).y(2).width(3).height(4).finish(); },
            [{ "type": "turbulence", "x": 1, "y": 2, "width": 3, "height": 4, "result": "a" }]
            => [{ "type": "turbulence", "x": 1, "y": 2, "width": 3, "height": 4 }];
        FilterRegionConfig::x: |ctx| { ctx.color_matrix().x(1).y(2).width(3).height(4).finish(); },
            [{ "type": "color_matrix", "x": 1, "y": 2, "width": 3, "height": 4, "result": "a" }]
            => [{ "type": "color_matrix", "x": 1, "y": 2, "width": 3, "height": 4 }];
        FilterRegionConfig::x:
            |ctx| { ctx.component_transfer().x(1).y(2).width(3).height(4).finish(); },
            [{
                "type": "component_transfer",
                "x": 1, "y": 2, "width": 3, "height": 4,
                "result": "a",
            }]
            => [{ "type": "component_transfer", "x": 1, "y": 2, "width": 3, "height": 4 }];
        FilterRegionConfig::x:
            |ctx| { ctx.displacement_map().x(1).y(2).width(3).height(4).finish(); },
            [{ "type": "displacement_map", "x": 1, "y": 2, "width": 3, "height": 4, "result": "a" }]
            => [{ "type": "displacement_map", "x": 1, "y": 2, "width": 3, "height": 4 }];
        FilterRegionConfig::x: |ctx| { ctx.composite().x(1).y(2).width(3).height(4).finish(); },
            [{ "type": "composite", "x": 1, "y": 2, "width": 3, "height": 4, "result": "a" }]
            => [{ "type": "composite", "x": 1, "y": 2, "width": 3, "height": 4 }];
        FilterRegionConfig::x: |ctx| { ctx.blend().x(1).y(2).width(3).height(4).finish(); },
            [{ "type": "blend", "x": 1, "y": 2, "width": 3, "height": 4, "result": "a" }]
            => [{ "type": "blend", "x": 1, "y": 2, "width": 3, "height": 4 }];
        FilterRegionConfig::x: |ctx| { ctx.merge().x(1).y(2).width(3).height(4).finish(); },
            [{
                "type": "merge", "inputs": [],
                "x": 1, "y": 2, "width": 3, "height": 4,
                "result": "a",
            }]
            => [{ "type": "merge", "inputs": [], "x": 1, "y": 2, "width": 3, "height": 4 }];
        FilterRegionConfig::x:
            |ctx| { ctx.specular_lighting(light).x(1).y(2).width(3).height(4).finish(); },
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
            |ctx| { ctx.diffuse_lighting(light).x(1).y(2).width(3).height(4).finish(); },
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
            |ctx| { ctx.convolve_matrix(vec![]).x(1).y(2).width(3).height(4).finish(); },
            [{
                "type": "convolve_matrix", "kernel_matrix": [],
                "x": 1, "y": 2, "width": 3, "height": 4,
                "result": "a",
            }]
            => [{
                "type": "convolve_matrix", "kernel_matrix": [],
                "x": 1, "y": 2, "width": 3, "height": 4,
            }];
        FilterRegionConfig::x: |ctx| { ctx.drop_shadow().x(1).y(2).width(3).height(4).finish(); },
            [{ "type": "drop_shadow", "x": 1, "y": 2, "width": 3, "height": 4, "result": "a" }]
            => [{ "type": "drop_shadow", "x": 1, "y": 2, "width": 3, "height": 4 }];
        FilterRegionConfig::x: |ctx| { ctx.morphology().x(1).y(2).width(3).height(4).finish(); },
            [{ "type": "morphology", "x": 1, "y": 2, "width": 3, "height": 4, "result": "a" }]
            => [{ "type": "morphology", "x": 1, "y": 2, "width": 3, "height": 4 }];
        FilterRegionConfig::x: |ctx| { ctx.offset().x(1).y(2).width(3).height(4).finish(); },
            [{ "type": "offset", "x": 1, "y": 2, "width": 3, "height": 4, "result": "a" }]
            => [{ "type": "offset", "x": 1, "y": 2, "width": 3, "height": 4 }];
        FilterRegionConfig::x: |ctx| { ctx.tile().x(1).y(2).width(3).height(4).finish(); },
            [{ "type": "tile", "x": 1, "y": 2, "width": 3, "height": 4, "result": "a" }]
            => [{ "type": "tile", "x": 1, "y": 2, "width": 3, "height": 4 }];
    })
}

/// Primitives that make or change colors.
fn colors() -> Vec<Case> {
    cases!(primitives {
        filter_primitives::Flood::color: |ctx| { ctx.flood().color(rgb(0xff0000)).finish(); },
            [{ "type": "flood", "color": "#ff0000" }];
        filter_primitives::Flood::opacity: |ctx| { ctx.flood().opacity(0.5).finish(); },
            [{ "type": "flood", "opacity": 0.5 }];

        filter_primitives::Image::cross_origin:
            |ctx| { ctx.image("a.png").cross_origin(CrossOrigin::Anonymous).finish(); },
            [{ "type": "image", "href": "a.png", "cross_origin": "anonymous" }];
        filter_primitives::Image::preserve_aspect_ratio:
            |ctx| {
                ctx.image("a.png")
                    .preserve_aspect_ratio(PreserveAspectRatio::new().align_none())
                    .finish();
            },
            [{ "type": "image", "href": "a.png", "preserve_aspect_ratio": "align_none" }];

        filter_primitives::Turbulence::base_freq: |ctx| { ctx.turbulence().base_freq((0.05, 0.1)).finish(); },
            [{ "type": "turbulence", "base_freq": [0.05, 0.1] }];
        filter_primitives::Turbulence::num_octaves: |ctx| { ctx.turbulence().num_octaves(3).finish(); },
            [{ "type": "turbulence", "num_octaves": 3 }];
        filter_primitives::Turbulence::seed: |ctx| { ctx.turbulence().seed(u64::MAX).finish(); },
            [{ "type": "turbulence", "seed": 18446744073709551615_u64 }];
        filter_primitives::Turbulence::kind:
            |ctx| { ctx.turbulence().kind(TurbulenceType::FractalNoise).finish(); },
            [{ "type": "turbulence", "kind": "fractal_noise" }];
        filter_primitives::Turbulence::fractal_noise: |ctx| { ctx.turbulence().fractal_noise().finish(); },
            [{ "type": "turbulence", "kind": "fractal_noise" }];
        filter_primitives::Turbulence::color_interpolation:
            |ctx| { ctx.turbulence().color_interpolation(ColorInterpolation::SRgb).finish(); },
            [{ "type": "turbulence", "color_interpolation": "srgb" }];

        filter_primitives::ColorMatrix::input:
            |ctx| { ctx.color_matrix().input(FilterInput::source_alpha()).finish(); },
            [{ "type": "color_matrix", "input": "source_alpha" }];
        filter_primitives::ColorMatrix::matrix:
            |ctx| {
                ctx.color_matrix()
                    .matrix([
                        [0.5, 0.0, 0.0, 0.0, 0.1],
                        [0.0, 0.5, 0.0, 0.0, 0.2],
                        [0.0, 0.0, 0.5, 0.0, 0.3],
                        [0.0, 0.0, 0.0, 1.0, 0.0],
                    ])
                    .finish();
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
        filter_primitives::ColorMatrix::saturate: |ctx| { ctx.color_matrix().saturate(0.5).finish(); },
            [{ "type": "color_matrix", "saturate": 0.5 }];
        filter_primitives::ColorMatrix::hue_rotate: |ctx| { ctx.color_matrix().hue_rotate(90.0).finish(); },
            [{ "type": "color_matrix", "hue_rotate": 90 }];
        filter_primitives::ColorMatrix::luminance_to_alpha:
            |ctx| { ctx.color_matrix().luminance_to_alpha().finish(); },
            [{ "type": "color_matrix", "matrix": "luminance_to_alpha" }];
        filter_primitives::ColorMatrix::identity: |ctx| { ctx.color_matrix().identity().finish(); },
            [{ "type": "color_matrix", "matrix": "identity" }] => [{ "type": "color_matrix" }];
        filter_primitives::ColorMatrix::color_interpolation:
            |ctx| { ctx.color_matrix().color_interpolation(ColorInterpolation::SRgb).finish(); },
            [{ "type": "color_matrix", "color_interpolation": "srgb" }];

        filter_primitives::ComponentTransfer::input:
            |ctx| { ctx.component_transfer().input(FilterInput::source_alpha()).finish(); },
            [{ "type": "component_transfer", "input": "source_alpha" }];
        filter_primitives::ComponentTransfer::func_r:
            |ctx| { ctx.component_transfer().func_r(TransferFunction::linear(2.0, 0.0)).finish(); },
            [{ "type": "component_transfer", "func_r": { "linear": { "slope": 2, "intercept": 0 } } }];
        filter_primitives::ComponentTransfer::func_g:
            |ctx| { ctx.component_transfer().func_g(TransferFunction::linear(2.0, 0.0)).finish(); },
            [{ "type": "component_transfer", "func_g": { "linear": { "slope": 2, "intercept": 0 } } }];
        filter_primitives::ComponentTransfer::func_b:
            |ctx| { ctx.component_transfer().func_b(TransferFunction::linear(2.0, 0.0)).finish(); },
            [{ "type": "component_transfer", "func_b": { "linear": { "slope": 2, "intercept": 0 } } }];
        filter_primitives::ComponentTransfer::func_a:
            |ctx| { ctx.component_transfer().func_a(TransferFunction::linear(2.0, 0.0)).finish(); },
            [{ "type": "component_transfer", "func_a": { "linear": { "slope": 2, "intercept": 0 } } }];
        filter_primitives::ComponentTransfer::color_interpolation:
            |ctx| {
                ctx.component_transfer().color_interpolation(ColorInterpolation::SRgb).finish();
            },
            [{ "type": "component_transfer", "color_interpolation": "srgb" }];
    })
}

/// Primitives with more than one input.
fn combinations() -> Vec<Case> {
    cases!(primitives {
        filter_primitives::Blend::input: |ctx| { ctx.blend().input(FilterInput::source_graphic()).finish(); },
            [{ "type": "blend", "input": "source_graphic" }];
        filter_primitives::Blend::input2: |ctx| { ctx.blend().input2(FilterInput::source_alpha()).finish(); },
            [{ "type": "blend", "input2": "source_alpha" }];
        filter_primitives::Blend::mode: |ctx| { ctx.blend().mode(BlendMode::Screen).finish(); },
            [{ "type": "blend", "mode": "screen" }];
        filter_primitives::Blend::color_interpolation:
            |ctx| { ctx.blend().color_interpolation(ColorInterpolation::SRgb).finish(); },
            [{ "type": "blend", "color_interpolation": "srgb" }];

        filter_primitives::Composite::input:
            |ctx| { ctx.composite().input(FilterInput::source_graphic()).finish(); },
            [{ "type": "composite", "input": "source_graphic" }];
        filter_primitives::Composite::input2: |ctx| { ctx.composite().input2(FilterInput::source_alpha()).finish(); },
            [{ "type": "composite", "input2": "source_alpha" }];
        filter_primitives::Composite::operator: |ctx| { ctx.composite().operator(CompositeOperator::xor()).finish(); },
            [{ "type": "composite", "operator": "xor" }];
        filter_primitives::Composite::color_interpolation:
            |ctx| { ctx.composite().color_interpolation(ColorInterpolation::SRgb).finish(); },
            [{ "type": "composite", "color_interpolation": "srgb" }];

        filter_primitives::DisplacementMap::input:
            |ctx| { ctx.displacement_map().input(FilterInput::source_graphic()).finish(); },
            [{ "type": "displacement_map", "input": "source_graphic" }];
        filter_primitives::DisplacementMap::map:
            |ctx| { ctx.displacement_map().map(FilterInput::source_alpha()).finish(); },
            [{ "type": "displacement_map", "map": "source_alpha" }];
        filter_primitives::DisplacementMap::scale: |ctx| { ctx.displacement_map().scale(20.0).finish(); },
            [{ "type": "displacement_map", "scale": 20 }];
        filter_primitives::DisplacementMap::x_channel:
            |ctx| { ctx.displacement_map().x_channel(ChannelSelector::R).finish(); },
            [{ "type": "displacement_map", "x_channel": "r" }];
        filter_primitives::DisplacementMap::y_channel:
            |ctx| { ctx.displacement_map().y_channel(ChannelSelector::G).finish(); },
            [{ "type": "displacement_map", "y_channel": "g" }];
        filter_primitives::DisplacementMap::color_interpolation:
            |ctx| {
                ctx.displacement_map().color_interpolation(ColorInterpolation::SRgb).finish();
            },
            [{ "type": "displacement_map", "color_interpolation": "srgb" }];

        filter_primitives::Merge::input:
            |ctx| {
                ctx.merge()
                    .input(FilterInput::source_alpha())
                    .input(FilterInput::source_graphic())
                    .finish();
            },
            [{ "type": "merge", "inputs": ["source_alpha", "source_graphic"] }];
        filter_primitives::Merge::inputs:
            |ctx| {
                let flood = ctx.flood().finish();
                let shifted = ctx.offset().input(FilterInput::source_graphic()).dx(4.0).finish();
                ctx.merge().inputs([shifted, flood]).finish();
            },
            [
                { "type": "flood", "result": "background" },
                { "type": "offset", "input": "source_graphic", "dx": 4, "result": "shifted" },
                { "type": "merge", "inputs": ["shifted", "background"] },
            ]
            => [
                { "type": "flood", "result": "result_1" },
                { "type": "offset", "input": "source_graphic", "dx": 4, "result": "result_2" },
                { "type": "merge", "inputs": ["result_2", "result_1"] },
            ];
        filter_primitives::Merge::color_interpolation:
            |ctx| { ctx.merge().color_interpolation(ColorInterpolation::SRgb).finish(); },
            [{ "type": "merge", "inputs": [], "color_interpolation": "srgb" }];
    })
}

/// Primitives that move / blur / change the shape of their input.
fn shapes() -> Vec<Case> {
    cases!(primitives {
        filter_primitives::GaussianBlur::input:
            |ctx| { ctx.gaussian_blur().input(FilterInput::source_alpha()).finish(); },
            [{ "type": "gaussian_blur", "input": "source_alpha" }];
        filter_primitives::GaussianBlur::std_deviation: |ctx| { ctx.gaussian_blur().std_deviation(4.0).finish(); },
            [{ "type": "gaussian_blur", "std_deviation": 4 }];
        filter_primitives::GaussianBlur::std_deviation:
            |ctx| { ctx.gaussian_blur().std_deviation((4.0, 0.0)).finish(); },
            [{ "type": "gaussian_blur", "std_deviation": [4, 0] }];
        filter_primitives::GaussianBlur::edge_mode: |ctx| { ctx.gaussian_blur().edge_mode(EdgeMode::Wrap).finish(); },
            [{ "type": "gaussian_blur", "edge_mode": "wrap" }];
        filter_primitives::GaussianBlur::color_interpolation:
            |ctx| { ctx.gaussian_blur().color_interpolation(ColorInterpolation::SRgb).finish(); },
            [{ "type": "gaussian_blur", "color_interpolation": "srgb" }];

        filter_primitives::ConvolveMatrix::input:
            |ctx| { ctx.convolve_matrix(vec![]).input(FilterInput::source_alpha()).finish(); },
            [{ "type": "convolve_matrix", "kernel_matrix": [], "input": "source_alpha" }];
        filter_primitives::ConvolveMatrix::order: |ctx| { ctx.convolve_matrix(vec![]).order((3, 1)).finish(); },
            [{ "type": "convolve_matrix", "kernel_matrix": [], "order": [3, 1] }];
        filter_primitives::ConvolveMatrix::divisor: |ctx| { ctx.convolve_matrix(vec![]).divisor(2.0).finish(); },
            [{ "type": "convolve_matrix", "kernel_matrix": [], "divisor": 2 }];
        filter_primitives::ConvolveMatrix::bias: |ctx| { ctx.convolve_matrix(vec![]).bias(0.5).finish(); },
            [{ "type": "convolve_matrix", "kernel_matrix": [], "bias": 0.5 }];
        filter_primitives::ConvolveMatrix::target_x: |ctx| { ctx.convolve_matrix(vec![]).target_x(1).finish(); },
            [{ "type": "convolve_matrix", "kernel_matrix": [], "target_x": 1 }];
        filter_primitives::ConvolveMatrix::target_y: |ctx| { ctx.convolve_matrix(vec![]).target_y(0).finish(); },
            [{ "type": "convolve_matrix", "kernel_matrix": [], "target_y": 0 }];
        filter_primitives::ConvolveMatrix::edge_mode:
            |ctx| { ctx.convolve_matrix(vec![]).edge_mode(EdgeMode::None).finish(); },
            [{ "type": "convolve_matrix", "kernel_matrix": [], "edge_mode": "none" }];
        filter_primitives::ConvolveMatrix::preserve_alpha:
            |ctx| { ctx.convolve_matrix(vec![]).preserve_alpha(true).finish(); },
            [{ "type": "convolve_matrix", "kernel_matrix": [], "preserve_alpha": true }];
        filter_primitives::ConvolveMatrix::color_interpolation:
            |ctx| {
                ctx.convolve_matrix(vec![]).color_interpolation(ColorInterpolation::SRgb).finish();
            },
            [{ "type": "convolve_matrix", "kernel_matrix": [], "color_interpolation": "srgb" }];

        filter_primitives::DropShadow::input: |ctx| { ctx.drop_shadow().input(FilterInput::source_alpha()).finish(); },
            [{ "type": "drop_shadow", "input": "source_alpha" }];
        filter_primitives::DropShadow::dx: |ctx| { ctx.drop_shadow().dx(4.0).finish(); },
            [{ "type": "drop_shadow", "dx": 4 }];
        filter_primitives::DropShadow::dy: |ctx| { ctx.drop_shadow().dy(4.0).finish(); },
            [{ "type": "drop_shadow", "dy": 4 }];
        filter_primitives::DropShadow::std_deviation: |ctx| { ctx.drop_shadow().std_deviation((1.0, 2.0)).finish(); },
            [{ "type": "drop_shadow", "std_deviation": [1, 2] }];
        filter_primitives::DropShadow::flood_color: |ctx| { ctx.drop_shadow().flood_color(rgb(0xff0000)).finish(); },
            [{ "type": "drop_shadow", "flood_color": "#ff0000" }];
        filter_primitives::DropShadow::flood_opacity: |ctx| { ctx.drop_shadow().flood_opacity(0.5).finish(); },
            [{ "type": "drop_shadow", "flood_opacity": 0.5 }];
        filter_primitives::DropShadow::color_interpolation:
            |ctx| { ctx.drop_shadow().color_interpolation(ColorInterpolation::SRgb).finish(); },
            [{ "type": "drop_shadow", "color_interpolation": "srgb" }];

        filter_primitives::Morphology::input: |ctx| { ctx.morphology().input(FilterInput::source_alpha()).finish(); },
            [{ "type": "morphology", "input": "source_alpha" }];
        filter_primitives::Morphology::operator:
            |ctx| { ctx.morphology().operator(MorphologyOperator::Dilate).finish(); },
            [{ "type": "morphology", "operator": "dilate" }];
        filter_primitives::Morphology::radius: |ctx| { ctx.morphology().radius((1.0, 2.0)).finish(); },
            [{ "type": "morphology", "radius": [1, 2] }];
        filter_primitives::Morphology::color_interpolation:
            |ctx| { ctx.morphology().color_interpolation(ColorInterpolation::SRgb).finish(); },
            [{ "type": "morphology", "color_interpolation": "srgb" }];

        filter_primitives::Offset::input: |ctx| { ctx.offset().input(FilterInput::source_alpha()).finish(); },
            [{ "type": "offset", "input": "source_alpha" }];
        filter_primitives::Offset::dx: |ctx| { ctx.offset().dx(4.0).finish(); }, [{ "type": "offset", "dx": 4 }];
        filter_primitives::Offset::dy: |ctx| { ctx.offset().dy(4.0).finish(); }, [{ "type": "offset", "dy": 4 }];

        filter_primitives::Tile::input: |ctx| { ctx.tile().input(FilterInput::source_alpha()).finish(); },
            [{ "type": "tile", "input": "source_alpha" }];
    })
}
