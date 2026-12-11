let grain = Filter::new(|ctx| {
    let noise = ctx
        .turbulence()
        .fractal_noise()
        .base_freq(0.9)
        .num_octaves(4)
        .finish();
    let gray = ctx
        .color_matrix()
        .input(noise)
        .matrix([
            [1.0, 0.0, 0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0, 1.0],
        ])
        .finish();
    let texture = ctx
        .composite()
        .input(gray)
        .input2(FilterInput::source_alpha())
        .operator(CompositeOperator::r#in())
        .finish();

    ctx.blend()
        .input(texture)
        .input2(FilterInput::source_graphic())
        .mode(BlendMode::Overlay)
        .finish();
})
    .color_interpolation(ColorInterpolation::SRgb);

decal! {
    Row {
        for fx in [Filter::default(), grain] {
            Block {}
                .size((160, 120))
                .background(LinearGradient::bottom_right().stops([
                    (0.0, rgb(0x7ce2fe)),
                    (1.0, rgb(0x3e63dd)),
                ]))
                .fx(fx)
        }
    }
        .padding(16)
        .gap(16)
        .background(rgb(0xffffff))
}
