decal! {
    Column {
        Snippet {
            let mut width = 50.0;
        }

        while width <= 250.0 {
            Block {}
                .size((width, 16.0))
                .background(rgb(0x3f3f3f))

            Snippet {
                width += 50.0;
            }
        }
    }
        .padding(16)
        .gap(8)
        .background(rgb(0xffffff))
}
