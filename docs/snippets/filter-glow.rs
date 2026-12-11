let glow = Filter::new(|ctx| {
    let halo = ctx
        .gaussian_blur()
        .input(FilterInput::source_graphic())
        .std_deviation(12.0)
        .finish();

    ctx.merge().inputs([halo, halo]).input(FilterInput::source_graphic()).finish();
})
    .x(pct(-100.0))
    .y(pct(-100.0))
    .width(pct(300.0))
    .height(pct(300.0));

decal! {
    Row {
        for color in [rgb(0xe5484d), rgb(0xffc53d), rgb(0x46a758)] {
            Block {}
                .size((28, 28))
                .corner_radius(pct(50.0))
                .background(color)
                .fx(glow.clone())
        }
    }
        .padding((32, 40))
        .gap(48)
}
