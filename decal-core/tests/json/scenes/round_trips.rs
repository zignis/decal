use super::read;
use crate::case::{
    compare,
    write,
};
use decal::prelude::*;
use serde_json::json;

/// Renders a scene as SVG.
fn svg(scene: &Scene) -> String {
    let fonts = FontRegistry::new()
        .load_font(
            "Inconsolata",
            include_bytes!("../../fixtures/Inconsolata.ttf").to_vec(),
        )
        .default_family("Inconsolata");
    let mut engine = Engine::new(EngineOptions::default().fonts(fonts));

    engine
        .vectorize(scene, &VectorizeOptions::default())
        .unwrap()
        .0
}

/// Checks that a node is the same after it is written and read even with all
/// other nodes around it.
fn round_trip(node: Node) {
    let mut scene = Scene::new(Row::new().size(400).font_size(16.0).finish());
    scene.append_child(scene.root_id(), Block::new().size(20).finish());
    scene.append_child(scene.root_id(), node);

    let json = write(&scene);
    let read = read(json.clone());

    assert_eq!(compare(&read, &scene), Ok(()), "{json}");
    assert_eq!(write(&read), json);
    assert_eq!(svg(&scene), svg(&read), "{json}");
}

#[test]
fn nodes_with_many_properties_are_the_same() {
    round_trip(
        Block::new()
            .size((pct(50), 120.into()))
            .min_size((10, 20))
            .max_size((300, 200))
            .aspect_ratio(1.5)
            .margin((1, 2, 3, 4))
            .padding((pct(5), 8.into()))
            .border_width((1, 2, 3))
            .border(rgb(0x00ff00))
            .border_style(BorderStyle::Dashed)
            .corner_radius((4, 8, 12, 16))
            .gap((4, 6))
            .align_items(AlignItems::FlexEnd)
            .align_self(AlignSelf::Center)
            .align_content(AlignContent::SpaceBetween)
            .justify_content(JustifyContent::SpaceEvenly)
            .flex_wrap(FlexWrap::WrapReverse)
            .flex_basis(pct(30))
            .flex_grow(2.0)
            .flex_shrink(0.5)
            .position(Position::Absolute)
            .overflow((Overflow::Hidden, Overflow::Visible))
            .display(Display::Flex)
            .flex_direction(FlexDirection::ColumnReverse)
            .opacity(0.25)
            .blend_mode(BlendMode::ColorDodge)
            .background([
                rgb(0xff0000)
                    .into_layer()
                    .opacity(0.5)
                    .blend_mode(BlendMode::Multiply),
                LinearGradient::angle(30.0)
                    .stops([(0.0, rgb(0x0000ff)), (1.0, rgb(0x00ff00))])
                    .into_layer(),
                RadialGradient::new()
                    .cx(pct(25))
                    .stop((0.0, rgb(0x00ff00)))
                    .into_layer(),
                Pattern::new("<path />".to_string())
                    .width(8)
                    .height(8)
                    .into_layer(),
                ImagePaint::new("a.png").top_left().width(0.5).into_layer(),
            ])
            .transform(
                Transform::matrix(1.0, 0.1, 0.2, 1.0, 5.0, 6.0)
                    .translate((10.0, 20.0))
                    .rotate_at(30.0, 1.0, 2.0)
                    .rotate_y(25.0),
            )
            .fx([Filter::blur(1.0), Filter::sepia(0.5)])
            .backdrop_fx(Filter::blur(4.0))
            .finish(),
    );
}

#[test]
fn texts_with_many_properties_are_the_same() {
    round_trip(
        Text::new(text! {
            "a ",
            ("b", { weight: FontWeight::Bold, color: rgb(0x0000ff), letter_spacing: 0.2 }),
            ("c", { style: FontStyle::Oblique, size: 30.0, line_height: 2.0 }),
            ("d", { features: [FontFeature::off(b"calt")] }),
        })
        .font_family("Inconsolata")
        .font_size(20.0)
        .line_height(1.5)
        .font_weight(FontWeight::Value(650))
        .font_style(FontStyle::Italic)
        .letter_spacing(0.1)
        .font_features([FontFeature::on(b"ss01"), FontFeature::new(b"cv01", 2)])
        .tab_size(4)
        .text_align(TextAlign::Center)
        .text_wrap(TextWrap::WordOrGlyph)
        .ellipsize(Ellipsize::End(2))
        .stencil(LinearGradient::top().stops([(0.0, rgb(0xff0000)), (1.0, rgb(0x00ff00))]))
        .stencil_scope(StencilScope::VectorGlyphs)
        .stencil_type(StencilType::Luminance)
        .finish(),
    );
}

#[test]
fn paths_with_many_properties_are_the_same() {
    round_trip(
        Path::new(
            PathData::new()
                .move_to(1.0 / 3.0, 0.0)
                .line_to(40.0, 0.5)
                .quad_to(40.0, 40.0, 20.0, 40.0)
                .cubic_to(10.0, 40.0, 0.0, 30.0, 0.0, 20.0)
                .close()
                .move_to(5.0, 5.0)
                .line_to(9.0, 9.0),
        )
        .fill(rgb(0xff0000))
        .fill_rule(FillRule::EvenOdd)
        .stroke(LinearGradient::new().stop((0.0, rgba(0x00ff0080))))
        .stroke_width(2.5)
        .stroke_cap(StrokeCap::Round)
        .stroke_join(StrokeJoin::Bevel)
        .finish(),
    );
}

#[test]
fn filters_with_many_primitives_are_the_same() {
    let filter = Filter::new(|ctx| {
        let flood = ctx.flood().color(rgb(0xff0000)).x(1).finish();
        let image = ctx.image("a.png").finish();
        let blur = ctx
            .gaussian_blur()
            .input(FilterInput::source_alpha())
            .std_deviation((1.0, 2.0))
            .finish();
        let noise = ctx.turbulence().base_freq(0.05).fractal_noise().finish();
        ctx.displacement_map().input(flood).map(noise).finish();
        ctx.composite()
            .input(blur)
            .input2(image)
            .operator(CompositeOperator::arithmetic(0.1, 0.2, 0.3, 0.4))
            .finish();
        ctx.blend().input(blur).input2(flood).finish();
        ctx.specular_lighting(LightSource::point_light(1.0, 2.0, 3.0))
            .lighting_color(rgb(0x00ff00))
            .finish();
        ctx.convolve_matrix(vec![1.0, 0.0, 0.0, 1.0])
            .order(2)
            .finish();
        ctx.merge()
            .inputs([flood, blur, flood])
            .input(FilterInput::source_graphic())
            .finish();
    });

    round_trip(
        Block::new()
            .size(20)
            .background(rgb(0xff0000))
            .fx(filter
                .filter_units(FilterUnits::UserSpaceOnUse)
                .color_interpolation(ColorInterpolation::SRgb)
                .x(5)
                .width(100))
            .finish(),
    );
}

#[cfg(feature = "grid")]
#[test]
fn grids_with_many_properties_are_the_same() {
    use decal::grid::*;

    round_trip(
        Grid::new()
            .size(100)
            .grid_template_columns(vec![
                length(20.0),
                percent(0.1),
                fr(1.5),
                minmax(length(10.0), fr(1.0)),
                repeat(3, vec![length(5.0), fr(1.0)]),
            ])
            .grid_template_rows(vec![repeat(RepetitionCount::AutoFill, vec![length(5.0)])])
            .grid_auto_rows(vec![length(20.0), TrackSize::auto()])
            .grid_auto_flow(GridAutoFlow::ColumnDense)
            .justify_items(JustifyItems::Center)
            .finish(),
    );
}

#[test]
fn any_svg_path_is_read() {
    let scene = read(json!({
        "type": "path",
        "data": "m10,10h20v20a5 5 0 0 1-5 5s-5 5-10 0t-5-5z",
        "fill": "black",
    }));

    assert!(svg(&scene).contains("M10 10 L30 10 L30 30 C"));
}
