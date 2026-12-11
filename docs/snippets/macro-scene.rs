fn badge(label: &str, color: u32) -> Scene {
    decal! {
        Row {
            Text(label)
        }
            .padding((4, 12))
            .corner_radius(3)
            .color(rgb(0xffffff))
            .background(rgb(color))
    }
}

decal! {
    Row {
        Scene(badge("stable", 0x29a383))
        Scene(badge("v0.1", 0x0090ff))
        Scene(badge("MIT", 0xab4aba))
    }
        .padding(16)
        .gap(8)
        .background(rgb(0xffffff))
}
