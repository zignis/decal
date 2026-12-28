use super::{
    drawn,
    fonts::{
        bitmap_fonts,
        boxed_bitmap_fonts,
    },
    glyph_bounds,
    vectorize_texts,
};
use decal::prelude::*;

#[test]
fn defines_repeated_bitmap_glyphs_once() {
    let svg = vectorize_texts(
        bitmap_fonts(),
        vec![
            Text::new("🫐🫐🥦").font_size(16.0),
            Text::new("🫐").font_size(16.0),
        ],
    );

    assert_eq!(svg.matches("<image").count(), 2);
    assert_eq!(svg.matches("<use").count(), 4);
}

#[test]
fn shares_bitmap_glyphs_among_sizes() {
    let svg = vectorize_texts(
        bitmap_fonts(),
        vec![
            Text::new("🫐").font_size(16.0),
            Text::new("🫐").font_size(40.0),
        ],
    );

    assert_eq!(svg.matches("<image").count(), 1);
    assert!(svg.contains(r#"width="136" height="128""#));
    assert_eq!(svg.matches("<use").count(), 2);
}

#[test]
fn draws_bitmap_glyphs_above_vector_stencil() {
    let svg = vectorize_texts(
        bitmap_fonts(),
        vec![
            Text::new("🫐🫐")
                .font_size(16.0)
                .stencil(Color::rgb(255, 0, 0))
                .stencil_scope(StencilScope::VectorGlyphs),
        ],
    );

    assert_eq!(svg.matches("<image").count(), 1);
    assert_eq!(drawn(&svg).matches("<use").count(), 2);
}

#[test]
fn masks_bitmap_glyphs_with_all_glyphs_stencil() {
    let svg = vectorize_texts(
        bitmap_fonts(),
        vec![
            Text::new("🫐🫐")
                .font_size(16.0)
                .stencil(Color::rgb(255, 0, 0))
                .stencil_scope(StencilScope::AllGlyphs),
        ],
    );

    // drawn only through the mask
    assert_eq!(svg.matches("<image").count(), 1);
    assert_eq!(svg.matches("<use").count(), 2);
    assert!(!drawn(&svg).contains("<use"));
}

#[test]
fn rasterizes_bitmap_glyphs() {
    let scene = Scene::new(Text::new("🫐").font_size(16.0).finish());
    let (pixmap, _) = Engine::new(EngineOptions::default().fonts(bitmap_fonts()))
        .rasterize(&scene, &RasterizeOptions::default())
        .unwrap();

    // blueberry color
    let pixel = pixmap.pixel(8, 8).unwrap();
    assert_eq!(
        (pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()),
        (48, 63, 159, 255)
    );
}

#[test]
fn draws_bitmap_glyphs_instead_of_their_outlines() {
    let svg = vectorize_texts(boxed_bitmap_fonts(), vec![Text::new("🫐").font_size(16.0)]);
    assert_eq!(svg.matches("<image").count(), 1);
    assert!(!svg.contains("<path"));
}

#[test]
fn places_bitmap_glyphs_from_the_corner_of_their_outlines() {
    // size of the bitmaps in pixels per em
    let size = 55.0;
    let em = |units: f32| size * units / 2048.0;
    let (ascent, descent) = (em(1900.0), em(500.0));
    let text = Text::new("🫐")
        .font_size(size)
        .line_height(ascent + descent);
    let bounds = glyph_bounds(boxed_bitmap_fonts(), text);
    // bitmap starts 14 pixels above the outline
    let bottom = ascent + em(1000.0) - 14.0;
    assert!((bounds.bottom() - bottom).abs() < 0.01, "{bounds:?}");
}
