use super::{
    drawn,
    fonts::layered_fonts,
    vectorize_texts,
};
use decal::prelude::*;

/// Palette colors of layers of `🫐` from Twemoji
const BLUEBERRIES_LAYERS: [&str; 3] = [
    r#"fill="rgb(92,145,59)""#,
    r#"fill="rgb(88,100,183)""#,
    r#"fill="rgb(170,141,216)""#,
];

#[test]
fn draws_layered_color_glyphs_as_paths() {
    let svg = vectorize_texts(layered_fonts(), vec![Text::new("🫐").font_size(16.0)]);
    assert!(!svg.contains("<image"));

    // from bottom layer to top
    let positions: Vec<usize> = BLUEBERRIES_LAYERS
        .iter()
        .map(|fill| svg.find(fill).unwrap())
        .collect();
    assert!(positions.is_sorted());
}

#[test]
fn draws_layered_color_glyphs_above_vector_stencil() {
    let svg = vectorize_texts(
        layered_fonts(),
        vec![
            Text::new("🫐")
                .font_size(16.0)
                .stencil(Color::rgb(255, 0, 0))
                .stencil_scope(StencilScope::VectorGlyphs),
        ],
    );

    let leaf = BLUEBERRIES_LAYERS[0];
    assert!(drawn(&svg).contains(leaf));
    assert_eq!(svg.matches(leaf).count(), 1);
}

#[test]
fn masks_layers_color_glyphs_with_all_glyphs_stencil() {
    let svg = vectorize_texts(
        layered_fonts(),
        vec![
            Text::new("🫐")
                .font_size(16.0)
                .stencil(Color::rgb(255, 0, 0))
                .stencil_scope(StencilScope::AllGlyphs),
        ],
    );

    // drawn only through the mask
    let leaf = BLUEBERRIES_LAYERS[0];
    assert!(svg.contains(leaf));
    assert!(!drawn(&svg).contains(leaf));
}

#[test]
fn rasterizes_layered_color_glyphs() {
    let scene = Scene::new(Text::new("🥦").font_size(16.0).finish());
    let (pixmap, _) = Engine::new(EngineOptions::default().fonts(layered_fonts()))
        .rasterize(&scene, &RasterizeOptions::default())
        .unwrap();

    // emoji pixel color
    let pixel = pixmap.pixel(6, 10).unwrap();
    assert_eq!(
        (pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()),
        (62, 114, 29, 255)
    );
}
