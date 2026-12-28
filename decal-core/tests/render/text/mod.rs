mod bitmap_glyphs;
mod features;
mod fonts;
mod layered_glyphs;
mod layout;

use decal::{
    prelude::*,
    usvg,
};

fn vectorize_texts(fonts: FontRegistry, texts: Vec<Text>) -> String {
    let mut scene = Scene::new(Column::new().finish());

    for text in texts {
        scene.append_child(scene.root_id(), text.finish());
    }

    Engine::new(EngineOptions::default().fonts(fonts))
        .vectorize(&scene, &VectorizeOptions::default())
        .unwrap()
        .0
}

/// Returns the area covered by the glyphs of a text.
fn glyph_bounds(fonts: FontRegistry, text: Text) -> usvg::Rect {
    let svg = vectorize_texts(fonts, vec![text]);

    usvg::Tree::from_str(&svg, &usvg::Options::default(), &usvg::Resolvers::default())
        .unwrap()
        .root()
        .bounding_box()
        .unwrap()
}

/// Returns the portion of the SVG drawn before the `<defs>` section.
fn drawn(svg: &str) -> &str {
    &svg[..svg.find("<defs>").unwrap()]
}
