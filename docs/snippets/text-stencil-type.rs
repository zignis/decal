let types = [StencilType::Alpha, StencilType::Luminance];

decal! {
    Column {
        for kind in types {
            Text(text!(
                ("white ", { color: rgb(0xffffff) }),
                ("gray ", { color: rgb(0x808080) }),
                ("black", { color: rgb(0x000000) })
            ))
                .font_size(48.0)
                .line_height(56.0)
                .font_weight(FontWeight::Bold)
                .stencil(LinearGradient::right().stops([
                    (0.0, rgb(0xe93d82)),
                    (1.0, rgb(0x6e56cf)),
                ]))
                .stencil_type(kind)
        }
    }
        .padding((16, 24))
        .gap(8)
        .background(rgb(0xffffff))
}
