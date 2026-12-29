let bevel = Filter::new(|ctx| {
    let bump = ctx.gaussian_blur(ctx.source_alpha()).std_deviation(3.0);
    let light = ctx
        .specular_lighting(bump, LightSource::distant_light(225.0, 45.0))
        .surface_scale(6.0)
        .specular_constant(1.0)
        .specular_exponent(24.0)
        .lighting_color(rgb(0xffffff));
    let shine = ctx.composite(light, ctx.source_alpha()).operator(CompositeOperator::In);

    ctx.composite(ctx.source_graphic(), shine)
        .operator(CompositeOperator::arithmetic(0.0, 1.0, 1.0, 0.0));
});

decal! {
    Row {
        Text("bevel").fx(bevel)
    }
        .padding((16, 32))
        .font_size(72.0)
        .line_height(88.0)
        .font_weight(FontWeight::Bold)
        .color(rgb(0x8b8d98))
        .background(rgb(0xf9f9f8))
}
