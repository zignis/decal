decal! {
    Block {}
        .size((360, 64))
        .background(
            LinearGradient::right()
                .stops([
                    (0.0, rgb(0xff0000)),
                    (1.0 / 6.0, rgb(0xffff00)),
                    (2.0 / 6.0, rgb(0x00ff00)),
                    (3.0 / 6.0, rgb(0x00ffff)),
                ])
                .stop(Stop::new().offset(4.0 / 6.0).color(rgb(0x0000ff)))
                .stop((5.0 / 6.0, rgb(0xff00ff)))
                .stop(Stop::new().offset_pct(100.0).color(rgb(0xff0000)).opacity(0.0)),
        )
}
