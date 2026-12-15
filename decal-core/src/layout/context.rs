use crate::{
    layout::{
        Backdrops,
        FontRegistry,
        LaidOutScene,
    },
    primitives::Size,
    svg::{
        Resource,
        Resources,
    },
};
use std::fmt::Write;

#[derive(Debug)]
pub(crate) struct RenderContext<'a, T>
where
    T: Write,
{
    pub(crate) scene: &'a LaidOutScene<'a>,
    pub(crate) out: &'a mut T,
    pub(crate) fonts: &'a mut FontRegistry,
    pub(crate) resources: &'a mut Resources, // added while rendering
    pub(crate) scene_size: Size<f32>,
    pub(crate) backdrops: Option<&'a mut Backdrops>,
}

impl<T> RenderContext<'_, T>
where
    T: Write,
{
    /// Adds a resource to the document unless the scene already has it.
    pub(crate) fn add_resource(&mut self, resource: Resource) {
        if !self.scene.resources().contains(&resource) {
            self.resources.get_or_add_resource(resource);
        }
    }
}
