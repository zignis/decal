let accent = rgb(0x3e63dd);

decal! {
    Column {
        Text(text!("the word ", ("قهوة", { color: accent }), " means coffee"))
        Text(text!("كلمة ", ("coffee", { color: accent }), " تعني قهوة"))
    }
        .padding(16)
        .background(rgb(0xffffff))
        .font_family("IBM Plex Sans Arabic")
        .font_size(32.0)
        .line_height(48.0)
}
