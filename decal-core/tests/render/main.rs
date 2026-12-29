#![cfg(not(target_arch = "wasm32"))]

use decal::{
    prelude::*,
    tiny_skia::Pixmap,
};

mod border;
mod filter;
mod image;
mod layout;
mod outlines;
mod path;
mod text;
mod transform;

/// Returns the SVG of a scene and its size.
fn vectorize(scene: &Scene) -> (String, Size<f32>) {
    Engine::new(EngineOptions::default())
        .vectorize(scene, &VectorizeOptions::default())
        .unwrap()
}

/// Returns the raster image data of a scene.
fn rasterize(scene: &Scene) -> Pixmap {
    let (pixmap, _) = Engine::new(EngineOptions::default())
        .rasterize(scene, &RasterizeOptions::default())
        .unwrap();
    pixmap
}
