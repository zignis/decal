let weights = [
    FontWeight::Thin,
    FontWeight::ExtraLight,
    FontWeight::Light,
    FontWeight::Normal,
    FontWeight::Medium,
    FontWeight::SemiBold,
    FontWeight::Bold,
];

decal! {
    Row {
        for weight in weights {
            Text("Aa").font_weight(weight)
        }
    }
        .padding(16)
        .gap(20)
        .font_size(40.0)
        .background(rgb(0xffffff))
}
