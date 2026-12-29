let grain = Filter::new(|ctx| {
    let noise = ctx.turbulence().fractal_noise().base_freq(0.9).num_octaves(4);
    let gray = ctx.color_matrix(noise).matrix([
        [1.0, 0.0, 0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 0.0, 1.0],
    ]);
    let texture = ctx.composite(gray, ctx.source_alpha()).operator(CompositeOperator::In);

    ctx.blend(texture, ctx.source_graphic()).mode(BlendMode::Overlay);
})
    .color_interpolation(ColorInterpolation::SRgb);

decal! {
    Row {
        for fx in [Filter::default(), grain] {
            Block {}
                .size((160, 120))
                .background(LinearGradient::bottom_right().stops([
                    (0.0, rgb(0xffc53d)),
                    (1.0, rgb(0xe54d2e)),
                ]))
                .fx(fx)
        }
    }
        .padding(16)
        .gap(16)
        .background(rgb(0xffffff))
}
