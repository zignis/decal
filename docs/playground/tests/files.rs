use decal_playground::{
    Options,
    Playground,
};

const SOURCE: &str = r##"
Row {
    Text(text! { "a", ("b", { family: "Mono", weight: FontWeight::Bold }) })
        .font_family("Serif")
        .font_weight(FontWeight::Value(350))
    Text("c").font_style(FontStyle::Italic)
    Image("photo.png", 4.0, 4.0)
    Image("https://example.com/a.png", 4.0, 4.0)
    Image("data:image/png;base64,", 4.0, 4.0)
    Block {}
        .size(4)
        .background(ImagePaint::new("paint.png"))
        .fx(Filter::new(|ctx| { ctx.image("filter.png"); }))
}
.size(100)
"##;

#[test]
fn lists_the_files_of_a_scene() {
    let mut playground = Playground::new("IBM Plex Sans");
    playground.add_image(
        "photo.png".to_string(),
        "data:image/png;base64,AA".to_string(),
    );

    let output = playground.render(SOURCE, &Options::new()).unwrap();
    let svg = String::from_utf8(output.bytes).unwrap();

    assert_eq!(output.families, ["Mono", "Serif"]);
    assert_eq!(output.weights, [350, 700]);
    assert!(output.italic);
    assert_eq!(
        output.missing_images,
        ["filter.png", "https://example.com/a.png", "paint.png"]
    );
    // only the render has the data of the image
    assert!(svg.contains("data:image/png;base64,AA"));
    assert!(output.json.contains(r#""source":"photo.png""#));
}
