let gradients = [
    LinearGradient::right(),
    LinearGradient::bottom(),
    LinearGradient::bottom_right(),
    LinearGradient::angle(60.0),
];

decal! {
    Row {
        for gradient in gradients {
            Block {}
                .size(80)
                .background(
                    gradient.stops([(0.0, rgb(0xffc53d)), (1.0, rgb(0xe54d2e))])
                )
        }
    }
        .padding(16)
        .gap(12)
        .background(rgb(0xffffff))
}
