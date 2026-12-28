use crate::vectorize;
use decal::prelude::*;

#[test]
fn scales_svg_image_to_layout_size() {
    let markup =
        r#"<svg width="16" height="16" viewBox="0 0 16 16"><rect width="16" height="16" /></svg>"#;
    let scene = Scene::new(
        Image::new(ImageSource::svg(markup), 16.0, 16.0)
            .size((64, 32))
            .finish(),
    );

    let (svg, _) = vectorize(&scene);

    assert!(svg.contains(&format!(
        r#"<svg width="64" height="32" viewBox="0 0 16 16">{markup}</svg>"#
    )));
}
