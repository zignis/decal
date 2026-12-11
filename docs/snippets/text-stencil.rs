decal! {
    Row {
        Text("Stencil")
            .font_size(64.0)
            .line_height(72.0)
            .font_weight(FontWeight::Bold)
            .stencil(LinearGradient::right().stops([
                (0.0, rgb(0x3e63dd)),
                (0.5, rgb(0xab4aba)),
                (1.0, rgb(0xab6400)),
            ]))
    }
        .padding((16, 24))
        .background(rgb(0xffffff))
}
