let visibility = "Public";
let active = true;

decal! {
    Row {
        if active {
            Block {}.size(10).corner_radius(5).background(rgb(0x29a383))
        }

        Text("zignis/decal").font_size(18.0).font_weight(FontWeight::Bold)

        if visibility == "Public" {
            Row {
                Text("PUBLIC")
            }
                .padding((2, 8))
                .font_size(12.0)
                .corner_radius(4)
                .color(rgb(0xffffff))
                .background(rgb(0x3e63dd))
        } else {
            Text("PRIVATE").font_size(12.0)
        }
    }
        .padding(16)
        .gap(10)
        .align_items(AlignItems::Center)
        .background(rgb(0xffffff))
}
