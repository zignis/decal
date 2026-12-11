let colors = [
    rgb(0x3e63dd),
    rgba(0x3e63dd80),
    rgb((171, 74, 186)),
    Color::rgba(171, 74, 186, 0.5),
    Color::parse("tomato"),
    Color::parse("hsl(164 60% 40%)"),
];

decal! {
    Row {
        for color in colors {
            Block {}.size(48).background(color)
        }
    }
        .padding(16)
        .gap(12)
        .background(rgb(0xffffff))
}
