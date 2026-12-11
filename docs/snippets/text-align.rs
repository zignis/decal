let paragraph = "decal lays out text with cosmic-text and renders glyphs as paths";
let modes = [TextAlign::Left, TextAlign::Center, TextAlign::Right, TextAlign::Justified];

decal! {
    Row {
        for mode in modes {
            Text(paragraph)
                .width(140)
                .text_align(mode)
        }
    }
        .padding(16)
        .gap(32)
        .font_size(16.0)
        .line_height(20.0)
        .background(rgb(0xffffff))
}
