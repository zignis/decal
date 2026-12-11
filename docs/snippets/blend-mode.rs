let modes = [BlendMode::Normal, BlendMode::Multiply, BlendMode::Screen, BlendMode::Difference];

decal! {
    Row {
        for mode in modes {
            Row {
                Block {}.size(64).corner_radius(32).background(rgb(0x3e63dd))
                Block {}
                    .size(64)
                    .corner_radius(32)
                    .margin_left(-28)
                    .blend_mode(mode)
                    .background(rgb(0x5c7c2f))
            }
                .padding(12)
                .background(rgb(0xe2e1de))
        }
    }
        .padding(16)
        .gap(12)
        .background(rgb(0xffffff))
}
