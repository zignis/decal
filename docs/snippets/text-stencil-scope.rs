let scopes = [StencilScope::AllGlyphs, StencilScope::VectorGlyphs];

decal! {
    Column {
        for scope in scopes {
            Text("this is an 🫒 olive")
                .font_size(48.0)
                .line_height(56.0)
                .font_weight(FontWeight::Bold)
                .stencil(LinearGradient::right().stops([
                    (0.0, rgb(0xffc53d)),
                    (1.0, rgb(0xe54d2e)),
                ]))
                .stencil_scope(scope)
        }
    }
        .padding((16, 24))
        .gap(8)
        .background(rgb(0xffffff))
}
