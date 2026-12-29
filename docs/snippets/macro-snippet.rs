decal! {
    Column {
        Snippet {
            let mut width = 50.0;
        }

        while width <= 250.0 {
            Block {}
                .size((width, 16.0))
                .background(rgb(0x8b8d98))

            Snippet {
                width += 50.0;
            }
        }
    }
        .padding(16)
        .gap(8)
        .background(rgb(0xffffff))
}
