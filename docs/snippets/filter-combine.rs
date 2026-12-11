let freedo = "<freedo.png>";

decal! {
    Row {
        Image(freedo, 150.0, 150.0)
            .fx([
                Filter::grayscale(1.0), 
                Filter::contrast(1.5), 
                Filter::blur(1.0)
            ])
    }
        .padding(16)
        .background(rgb(0xffffff))
}
