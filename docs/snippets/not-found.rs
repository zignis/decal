let glow = Filter::new(|ctx| {
    let blur = ctx.gaussian_blur(ctx.source_alpha()).std_deviation(24.0);
    let light = ctx.flood().color(rgba(0xffffff59));
    let halo = ctx.composite(light, blur).operator(CompositeOperator::In);

    ctx.merge((halo, ctx.source_graphic()));
});

let dots = Pattern::new(r##"<circle cx="2" cy="2" r="1" fill="#ffffff" fill-opacity="0.12" />"##.into())
    .pattern_units(PatternUnits::UserSpaceOnUse)
    .width(20)
    .height(20);

decal! {
    Column {
        Text("404")
            .font_size(168.0)
            .line_height(168.0)
            .font_weight(FontWeight::Bold)
            .letter_spacing(-0.04)
            .stencil(LinearGradient::bottom().stops([
                (0.0, rgb(0xffffff)),
                (1.0, rgba(0xffffff33)),
            ]))
            .fx(glow)
    }
        .size((720, 380))
        .justify_content(JustifyContent::Center)
        .align_items(AlignItems::Center)
        .overflow_hidden()
        .background([
            rgb(0x09090b).into_layer(),
            dots.into_layer(),
            RadialGradient::new()
                .cy(pct(50.0))
                .r(pct(60.0))
                .stops([(0.0, rgba(0xffffff1f)), (1.0, rgba(0xffffff00))])
                .into_layer(),
        ])
}
