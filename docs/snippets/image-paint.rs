let dice = "https://raw.githubusercontent.com/zignis/decal/main/decal-core/tests/fixtures/4_dice.png";

decal! {
    Row {
        Block {}
            .size((160, 120))
            .background(ImagePaint::new(dice))

        Block {}
            .size((160, 120))
            .background([
                rgb(0x1f2d5c).into_layer(),
                ImagePaint::new(dice).width(0.5).height(0.5).bottom_right().into_layer(),
            ])
    }
        .padding(16)
        .gap(16)
        .background(rgb(0xffffff))
}
