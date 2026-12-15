use crate::{
    layout::{
        FontRegistry,
        LaidOutScene,
        RenderContext,
        Scene,
    },
    primitives::Size,
    svg::Resources,
};

/// Renders with a context over an empty scene.
///
/// Returns the output and the resources added while rendering.
pub(crate) fn render_test<F>(render: F) -> (String, Resources)
where
    F: FnOnce(&mut RenderContext<String>) -> std::fmt::Result,
{
    let scene = Scene::empty();
    let mut fonts = FontRegistry::new();
    let laid_out = LaidOutScene::new(&scene, &mut fonts);
    let mut out = String::new();
    let mut resources = Resources::default();

    render(&mut RenderContext {
        scene: &laid_out,
        out: &mut out,
        fonts: &mut fonts,
        resources: &mut resources,
        scene_size: Size::from_values(0.0, 0.0),
        backdrops: None,
    })
    .unwrap();

    (out, resources)
}
