let freedo = "<freedo.png>";

decal! {
    Row {
        Block {}
            .size((120, 120))
            .background(ImagePaint::new(freedo))

        Block {}
            .size((120, 120))
            .background([
                rgb(0x1f2d5c).into_layer(),
                ImagePaint::new(freedo).width(0.5).height(0.5).bottom_right().into_layer(),
            ])
    }
        .padding(16)
        .gap(16)
        .background(rgb(0xffffff))
}
