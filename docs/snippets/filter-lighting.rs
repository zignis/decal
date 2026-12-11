let bevel = Filter::new(|ctx| {
    let bump = ctx
        .gaussian_blur()
        .input(FilterInput::source_alpha())
        .std_deviation(3.0)
        .finish();
    let light = ctx
        .specular_lighting(LightSource::distant_light(225.0, 45.0))
        .input(bump)
        .surface_scale(6.0)
        .specular_constant(1.0)
        .specular_exponent(24.0)
        .lighting_color(rgb(0xffffff))
        .finish();
    let shine = ctx
        .composite()
        .input(light)
        .input2(FilterInput::source_alpha())
        .operator(CompositeOperator::r#in())
        .finish();

    ctx.composite()
        .input(FilterInput::source_graphic())
        .input2(shine)
        .operator(CompositeOperator::arithmetic(0.0, 1.0, 1.0, 0.0))
        .finish();
});

decal! {
    Row {
        Text("bevel").fx(bevel)
    }
        .padding((16, 32))
        .font_size(72.0)
        .line_height(88.0)
        .font_weight(FontWeight::Bold)
        .color(rgb(0x3e63dd))
        .background(rgb(0xf9f9f8))
}
