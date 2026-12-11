let methods = [SpreadMethod::Pad, SpreadMethod::Reflect, SpreadMethod::Repeat];

decal! {
    Column {
        for method in methods {
            Block {}
                .size((360, 32))
                .background(
                    LinearGradient::new()
                        .x1(pct(40.0))
                        .x2(pct(60.0))
                        .spread_method(method)
                        .stops([(0.0, rgb(0x3e63dd)), (1.0, rgb(0x1f2d5c))]),
                )
        }
    }
        .padding(16)
        .gap(8)
        .background(rgb(0xffffff))
}
