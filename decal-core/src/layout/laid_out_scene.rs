use crate::{
    error::{
        RasterizeError,
        VectorizeError,
    },
    layout::{
        Backdrops,
        FontRegistry,
        ImageCache,
        LaidOutNode,
        LayoutTree,
        ROOT_ID,
        RasterizeOptions,
        RenderContext,
        Scene,
        SvgDimensions,
        VectorizeOptions,
        render_backdrop,
    },
    prelude::ViewBox,
    primitives::{
        Size,
        has_area,
    },
    svg::Resources,
    utils::ElementWriter,
};
use hashbrown::HashSet;
use resvg::render;
use std::{
    fmt::Write,
    sync::Arc,
};
use taffy::{
    compute_root_layout,
    prelude::TaffyMaxContent,
    round_layout,
};
use tiny_skia::Pixmap;
use usvg::{
    Resolvers,
    Tree,
};

/// A scene with its computed layout and shaped text.
#[derive(Debug)]
pub(crate) struct LaidOutScene<'a> {
    scene: &'a Scene,
    nodes: Vec<LaidOutNode<'a>>,
}

impl<'a> LaidOutScene<'a> {
    /// Computes the layout of a scene.
    pub(crate) fn new(scene: &'a Scene, fonts: &mut FontRegistry) -> Self {
        let mut tree = LayoutTree::new(scene.nodes(), fonts);

        if !scene.nodes().is_empty() {
            let root_id = taffy::NodeId::from(ROOT_ID);
            compute_root_layout(&mut tree, root_id, taffy::Size::MAX_CONTENT);
            round_layout(&mut tree, root_id);
        }

        Self {
            scene,
            nodes: tree.into_nodes(),
        }
    }

    /// Returns the resources of the scene.
    pub(crate) fn resources(&self) -> &'a Resources {
        &self.scene.resources
    }

    /// Returns the node with the given id.
    pub(crate) fn node(&self, id: usize) -> &LaidOutNode<'a> {
        &self.nodes[id]
    }

    /// Returns the laid out nodes indexed by id.
    pub(crate) fn nodes(&self) -> &[LaidOutNode<'a>] {
        &self.nodes
    }

    /// Returns the size of the scene.
    fn size(&self) -> Result<Size<f32>, VectorizeError> {
        if self.nodes.is_empty() {
            return Err(VectorizeError::EmptyScene);
        }

        let size = Size::from_taffy(self.nodes[ROOT_ID].layout.size);

        if size.width == 0.0 || size.height == 0.0 {
            return Err(VectorizeError::InvalidSize);
        }

        Ok(size)
    }

    /// Returns the size of the raster image.
    pub(crate) fn pixmap_size(
        &self,
        options: &RasterizeOptions,
    ) -> Result<Size<u32>, RasterizeError> {
        let size = self.size()?;
        let pixels = Size::from_values(
            (size.width * options.scale).ceil() as u32,
            (size.height * options.scale).ceil() as u32,
        );

        if let Some(max) = options.max_size
            && (pixels.width > max.width || pixels.height > max.height)
        {
            return Err(RasterizeError::TooLarge { size: pixels });
        }

        Ok(pixels)
    }

    /// Streams the vectorized SVG representation into the given output writer.
    ///
    /// Returns the size of the scene.
    pub(crate) fn stream_vector<T>(
        &self,
        out: &mut T,
        fonts: &mut FontRegistry,
        options: &VectorizeOptions,
    ) -> Result<Size<f32>, VectorizeError>
    where
        T: Write,
    {
        let size = self.size()?;

        if !options.omit_generator {
            writeln!(
                out,
                "<!-- Generator: Decal {} -->",
                env!("CARGO_PKG_VERSION")
            )?;
        }

        let view_box = ViewBox::new(0.0, 0.0, size.width, size.height);
        let mut svg = ElementWriter::new(out, "svg")?
            .attr_if(
                "xmlns",
                "http://www.w3.org/2000/svg",
                !options.omit_svg_xmlns,
            )?
            .attr("viewBox", (view_box,))?;

        match &options.svg_dimensions {
            SvgDimensions::Omit => {}
            SvgDimensions::Layout => {
                svg = svg.attrs([("width", size.width), ("height", size.height)])?;
            }
            SvgDimensions::Custom { width, height } => {
                svg = svg.attrs([("width", width.as_str()), ("height", height.as_str())])?;
            }
        }

        svg.open()?;

        //

        let mut backdrops = Backdrops::plan(self, size);
        let mut added = Resources::default();

        self.emit_node(
            &mut RenderContext {
                scene: self,
                out,
                fonts,
                resources: &mut added,
                scene_size: size,
                backdrops: backdrops.as_mut(),
            },
            ROOT_ID,
        )?;

        if options.debug {
            self.render_outlines(out, options, ROOT_ID, usvg::Transform::identity())?;
        }

        //

        let resources = self.resources();

        if !resources.is_empty() || !added.is_empty() {
            ElementWriter::new(out, "defs")?
                .content(|out| out.write_fmt(format_args!("{resources}{added}")))?
                .close()?;
        }

        ElementWriter::close_tag(out, "svg")?;

        Ok(size)
    }

    /// Vectorizes the scene into an SVG string.
    ///
    /// Returns the SVG and the size of the scene.
    pub(crate) fn vectorize(
        &self,
        fonts: &mut FontRegistry,
        options: &VectorizeOptions,
    ) -> Result<(String, Size<f32>), VectorizeError> {
        let mut out = String::with_capacity(self.scene.estimate_svg_len());
        self.stream_vector(&mut out, fonts, options)
            .map(|size| (out, size))
    }

    /// Rasterizes the scene into a [`Pixmap`] of the given size.
    ///
    /// `failed` holds the `href`s of images that failed to load while
    /// preloading.
    ///
    /// Returns the pixmap and the size of the scene before scaling.
    pub(crate) fn rasterize(
        &self,
        fonts: &mut FontRegistry,
        image_cache: &ImageCache,
        failed: &HashSet<String>,
        pixels: Size<u32>,
        options: &RasterizeOptions,
    ) -> Result<(Pixmap, Size<f32>), RasterizeError> {
        let tf = options
            .root_transform
            .post_scale(options.scale, options.scale);
        let usvg_options = usvg::Options {
            shape_rendering: options.shape_rendering,
            text_rendering: options.text_rendering,
            image_rendering: options.image_rendering,
            ..Default::default()
        };
        let mut resolvers = Resolvers::default();

        resolvers.image_href.resolve_string = Box::new(
            move |href: &str, usvg_opts: &usvg::Options, resolvers: &Resolvers| {
                image_cache.resolve(failed, href, &options.image, usvg_opts, resolvers)
            },
        );

        if let Some(ref resolve_data) = options.image.href_data_resolver {
            resolvers.image_href.resolve_data = Box::new(
                move |mime: &str, data: Arc<Vec<u8>>, opts: &usvg::Options, _: &Resolvers| {
                    resolve_data(mime, data, opts)
                },
            );
        }

        let (svg, size) = self.vectorize(fonts, &options.vectorize_options)?;
        let tree =
            Tree::from_str(&svg, &usvg_options, &resolvers).map_err(RasterizeError::Parse)?;
        let mut pixmap =
            Pixmap::new(pixels.width, pixels.height).ok_or(RasterizeError::PixmapAlloc)?;

        render(&tree, tf, &mut pixmap.as_mut());

        Ok((pixmap, size))
    }

    /// Renders the debug outlines of a node and its subtree.
    ///
    /// `parent` is the transform of the parent relative to the scene.
    fn render_outlines<T>(
        &self,
        out: &mut T,
        options: &VectorizeOptions,
        id: usize,
        parent: usvg::Transform,
    ) -> std::fmt::Result
    where
        T: Write,
    {
        let node = &self.nodes[id];
        let transform = parent.pre_concat(node.local_transform());

        if !node.node.is_painted() || !has_area(transform) {
            return Ok(());
        }

        node.render_outline(out, options, transform)?;

        for &child_id in node.children() {
            self.render_outlines(out, options, child_id, transform)?;
        }

        Ok(())
    }

    /// Emits a node and its subtree into the render context.
    pub(crate) fn emit_node<T>(
        &self,
        ctx: &mut RenderContext<T>,
        id: usize,
    ) -> Result<(), VectorizeError>
    where
        T: Write,
    {
        let node = &self.nodes[id];

        if !node.node.is_painted() || node.is_collapsed() {
            return Ok(());
        }

        let backdrop = render_backdrop(ctx, id)?;
        let bounds = node.pre_emit(ctx, backdrop)?;

        for &child_id in node.children() {
            self.emit_node(ctx, child_id)?;
        }

        node.post_emit(ctx)?;

        if let Some(backdrops) = ctx.backdrops.as_deref_mut() {
            backdrops.record(node, id, bounds);
        }

        Ok(())
    }
}
