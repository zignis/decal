decal! {
    Block {}
        .size((320, 160))
        .background([
            rgb(0xdf3478).into_layer(),
            RadialGradient::new()
                .cx(0)
                .cy(0)
                .r(pct(80.0))
                .stops([(0.0, rgb(0xffc53d)), (1.0, rgba(0xffc53d00))])
                .into_layer()
                .blend_mode(BlendMode::Screen),
            LinearGradient::right()
                .stops([(0.0, rgba(0xffffff00)), (1.0, rgba(0xffffff66))])
                .into_layer(),
        ])
}
