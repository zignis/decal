use crate::{
    rasterize,
    vectorize,
};
use decal::prelude::*;

/// Rasterizes a block with red border of the given style. Returns the alpha
/// at each of the given pixels.
fn border_alphas<const N: usize>(
    size: (f32, f32),
    width: f32,
    style: BorderStyle,
    pixels: [(u32, u32); N],
) -> [u8; N] {
    let scene = Scene::new(
        Block::new()
            .size(size)
            .border_width(width)
            .border(Color::rgb(255, 0, 0))
            .border_style(style)
            .finish(),
    );

    let pixmap = rasterize(&scene);
    pixels.map(|(x, y)| pixmap.pixel(x, y).unwrap().alpha())
}

#[test]
fn leaves_gaps_between_dashes() {
    // dash over the corner, gap and next dash
    let alphas = border_alphas(
        (100.0, 40.0),
        4.0,
        BorderStyle::Dashed,
        [(1, 1), (8, 1), (13, 1)],
    );
    assert_eq!(alphas, [255, 0, 255]);
}

#[test]
fn leaves_gaps_between_dots() {
    // dot, gap and inside of the border
    let alphas = border_alphas(
        (40.0, 40.0),
        4.0,
        BorderStyle::Dotted,
        [(9, 2), (12, 2), (20, 20)],
    );
    assert_eq!(alphas, [255, 0, 0]);
}

#[test]
fn leaves_gap_between_double_lines() {
    // outer line, gap and inner line of the left side
    let alphas = border_alphas(
        (30.0, 30.0),
        6.0,
        BorderStyle::Double,
        [(1, 15), (3, 15), (5, 15), (15, 15)],
    );
    assert_eq!(alphas, [255, 0, 255, 0]);
}

#[test]
fn clips_gradient_border_to_dashes() {
    let gradient =
        LinearGradient::right().stops([(0.0, Color::rgb(255, 0, 0)), (1.0, Color::rgb(0, 0, 255))]);
    let scene = Scene::new(
        Block::new()
            .size((100, 40))
            .border_width(4)
            .border(gradient)
            .border_style(BorderStyle::Dashed)
            .finish(),
    );

    let (svg, _) = vectorize(&scene);

    // gradient spans the border box
    assert_eq!(svg.matches("<clipPath").count(), 1);
    assert!(svg.contains(r#"fill-rule="evenodd""#));
    assert!(svg.contains(r#"clip-path="url(#"#));
}
