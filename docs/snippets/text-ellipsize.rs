let paragraph = "long text can be truncated after a set number of lines, and the cut can be placed at the start, in the middle, or at the end of the text.";

decal! {
    Column {
        Text(paragraph).ellipsize(Ellipsize::End(1))
        Text(paragraph).ellipsize(Ellipsize::Middle(1))
        Text(paragraph).ellipsize(Ellipsize::End(2))
    }
        .width(320)
        .padding(16)
        .gap(16)
        .font_size(16.0)
        .background(rgb(0xffffff))
}
