let freedo = "<freedo.png>";

decal! {
    Column {
        Image(freedo, 200.0, 200.0)

        Row {
            Block {}
                .size(100)
                .background(rgba(0xffffff3d))
                .backdrop_fx(Filter::blur(5.0))

            Block {}
                .size(100)
                .backdrop_fx(Filter::invert(1.0))
        }
            .gap(12)
            .margin_top(-100)
    }
        .padding(16)
        .background(rgb(0x3e63dd))
}
