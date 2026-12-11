decal! {
    Column {
        Text("Larger size").font_size(28.0).line_height(34.0)
        Text("Bold weight").font_weight(FontWeight::Bold)
        Text("Italic serif").font_family("Texturina").font_style(FontStyle::Italic)
        Text("Monospace family").font_family("IBM Plex Mono")
        Text("WIDE LETTER SPACING").font_size(13.0).letter_spacing(0.2)
        Text("Colored text").color(rgb(0x3e63dd))
    }
        .padding(16)
        .gap(4)
        .background(rgb(0xffffff))
}
