let code = "loop {\n\tif done {\n\t\tbreak;\n\t}\n}";

decal! {
    Row {
        for size in [2, 4, 8] {
            Column {
                Text(code).tab_size(size)

                Row {
                    Text(format!("tab_size({size})"))
                        .font_size(14.0)
                        .color(rgb(0x60646c))
                }
                    .padding_top(8)
                    .border_top_width(1)
                    .border(rgb(0xd9d9e0))
            }
                .gap(16)
        }
    }
        .gap(32)
        .padding(16)
        .background(rgb(0xffffff))
        .font_family("IBM Plex Mono")
}
