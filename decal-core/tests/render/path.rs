use crate::{
    rasterize,
    vectorize,
};
use decal::prelude::*;

fn triangle() -> PathData {
    PathData::polygon([(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)])
}

#[test]
fn renders_path() {
    let scene = Scene::new(
        Path::new(triangle())
            .fill(Color::rgb(255, 0, 0))
            .stroke(Color::rgb(0, 0, 0))
            .stroke_width(2.0)
            .stroke_join(StrokeJoin::Round)
            .finish(),
    );

    let (svg, size) = vectorize(&scene);

    // stroke does not change the layout
    assert_eq!((size.width(), size.height()), (10.0, 10.0));
    assert!(svg.contains(r#"<path d="M0 0 L10 0 L10 10 Z" fill=""#));
    assert!(svg.contains(r#"stroke-width="2" stroke-linejoin="round""#));
}

#[test]
fn skips_unpainted_path() {
    let scene = Scene::new(Path::new(triangle()).finish());
    let (svg, _) = vectorize(&scene);
    assert!(!svg.contains("M0 0 L10 0"));
}

#[test]
fn defines_path_gradient() {
    let gradient = LinearGradient::bottom()
        .stops([(0.0, Color::rgb(255, 0, 0)), (1.0, Color::rgb(0, 0, 255))]);
    let scene = Scene::new(Path::new(triangle()).fill(gradient).finish());
    let (svg, _) = vectorize(&scene);

    assert!(svg.contains("<linearGradient"));
    assert!(svg.contains(r#"fill="url(#"#));
}

#[test]
fn rasterizes_path() {
    let scene = Scene::new(Path::new(triangle()).fill(Color::rgb(255, 0, 0)).finish());
    let pixmap = rasterize(&scene);

    // inside the triangle and across its diagonal
    assert_eq!(pixmap.pixel(8, 2).unwrap().red(), 255);
    assert_eq!(pixmap.pixel(2, 8).unwrap().alpha(), 0);
}
