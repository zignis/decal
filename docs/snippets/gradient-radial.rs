decal! {
    Row {
        Block {}
            .size(120)
            .background(RadialGradient::new().stops([
                (0.0, rgb(0xffc53d)),
                (1.0, rgb(0xe54d2e)),
            ]))

        Block {}
            .size(120)
            .background(
                RadialGradient::new()
                    .fx(pct(30.0))
                    .fy(pct(30.0))
                    .r(pct(60.0))
                    .stops([(0.0, rgb(0xffffff)), (1.0, rgb(0x3a5bc7))]),
            )
    }
        .padding(16)
        .gap(16)
        .background(rgb(0xffffff))
}
