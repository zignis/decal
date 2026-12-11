decal! {
    Column {
        Text("Workspace").font_size(20.0).font_weight(FontWeight::Bold)

        Row {
            Block {}.size(42).corner_radius(8).background(rgb(0x5c7c2f))
            Column {
                Text("math.rs").font_weight(FontWeight::Bold)
                Text("Modified 14 minutes ago").color(rgb(0x63635e))
            }
        }
            .gap(12)
            .align_items(AlignItems::Center)
    }
        .padding(16)
        .gap(16)
        .background(rgb(0xffffff))
}
