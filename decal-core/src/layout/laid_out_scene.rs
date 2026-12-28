#[cfg(fetch_sync)]
use crate::layout::fetch::fetch_image_sync;
use crate::{
    error::{
        RasterizeError,
        VectorizeError,
    },
    layout::{
        Backdrops,
        CachedImage,
        FontRegistry,
        ImageCache,
        ImageOptions,
        LaidOutNode,
        Node,
        NodeKind,
        ROOT_ID,
        RasterizeOptions,
        RenderContext,
        Scene,
        SvgDimensions,
        TextLayout,
        VectorizeOptions,
        render_backdrop,
    },
    prelude::ViewBox,
    primitives::Size,
    svg::Resources,
    utils::ElementWriter,
};
use hashbrown::HashSet;
use resvg::render;
use std::{
    fmt::Write,
    sync::Arc,
};
#[cfg(feature = "grid")]
use taffy::compute_grid_layout;
use taffy::{
    CacheTree,
    LayoutPartialTree,
    RoundTree,
    TraversePartialTree,
    TraverseTree,
    compute_block_layout,
    compute_cached_layout,
    compute_flexbox_layout,
    compute_leaf_layout,
    compute_root_layout,
    prelude::TaffyMaxContent,
    round_layout,
};
use tiny_skia::Pixmap;
use usvg::{
    ImageKind,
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
        if self.nodes.is_empty() {
            return Err(VectorizeError::EmptyScene);
        }

        let size = Size::from(self.nodes[ROOT_ID].layout.size);

        if size.width == 0.0 || size.height == 0.0 {
            return Err(VectorizeError::InvalidSize);
        }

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
            self.render_outlines(out, ROOT_ID, usvg::Transform::identity())?;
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

    /// Rasterizes the scene into a [`Pixmap`].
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
        options: &RasterizeOptions,
    ) -> Result<(Pixmap, Size<f32>), RasterizeError> {
        let scale = options.scale;
        let tf = options.root_transform.post_scale(scale, scale);
        let usvg_options = usvg::Options {
            shape_rendering: options.shape_rendering,
            text_rendering: options.text_rendering,
            image_rendering: options.image_rendering,
            ..Default::default()
        };
        let mut resolvers = Resolvers::default();

        resolvers.image_href.resolve_string = Box::new(
            move |href: &str, usvg_opts: &usvg::Options, resolvers: &Resolvers| {
                fetch_image_cached(
                    image_cache,
                    failed,
                    href,
                    &options.image,
                    usvg_opts,
                    resolvers,
                )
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
        let mut pixmap = Pixmap::new(
            (size.width() * scale).ceil() as u32,
            (size.height() * scale).ceil() as u32,
        )
        .ok_or(RasterizeError::PixmapAlloc)?;

        render(&tree, tf, &mut pixmap.as_mut());

        Ok((pixmap, size))
    }

    /// Renders the debug outlines of a node and its subtree.
    ///
    /// `parent` is the transform of the parent relative to the scene.
    fn render_outlines<T>(
        &self,
        out: &mut T,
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

        node.render_outline(out, transform)?;

        for &child_id in node.children() {
            self.render_outlines(out, child_id, transform)?;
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

        if !node.node.is_painted() {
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

/// Resolves and caches external images referenced by `href`.
///
/// `failed` holds the `href`s of images that failed to load while preloading.
/// `resolvers` load images nested in SVG images.
///
/// Returns `None` if the image cannot be loaded.
///
/// [`Options`]: usvg::Options
fn fetch_image_cached(
    image_cache: &ImageCache,
    failed: &HashSet<String>,
    href: &str,
    opts: &ImageOptions,
    usvg_opts: &usvg::Options,
    resolvers: &Resolvers,
) -> Option<ImageKind> {
    if let Some(image) = image_cache.lock().get(href) {
        return image.clone().into_image_kind(usvg_opts, resolvers);
    }

    // skip images that already failed in this render
    if failed.contains(href) {
        return None;
    }

    let image = if let Some(resolve) = &opts.href_string_resolver {
        resolve(href, usvg_opts).map(|img| CachedImage::Resolved(Box::new(img)))
    } else {
        // blocking fetch
        #[cfg(fetch_sync)]
        {
            fetch_image_sync(href, opts.fetch_timeout)
        }

        // this will only be called when the `fetch` feature is disabled and the user
        // hasn't provided a href resolver; image will already be resolved and preloaded
        // into the cache when using the `fetch-async` feature or targeting WASM
        #[cfg(not(fetch_sync))]
        {
            log::warn!(
                "failed to get image `{href}`: `fetch` feature is disabled and image resolver is not provided",
            );

            None
        }
    };

    if let Some(kind) = image.clone() {
        image_cache.lock().push(href.to_string(), kind);
    }

    image.and_then(|img| img.into_image_kind(usvg_opts, resolvers))
}

/// Outlines the bounding boxes (red) and the stroke bounding boxes (blue) of
/// every node in the tree.
fn draw_debug_bboxes(tree: &Tree, pixmap: &mut Pixmap, tf: tiny_skia::Transform) {
    let mut bboxes = Vec::new();
    let mut stroke_bboxes = Vec::new();
    collect_bboxes(tree.root(), &mut bboxes, &mut stroke_bboxes);

    let stroke = tiny_skia::Stroke::default();
    let mut paint = tiny_skia::Paint::default();
    let red = tiny_skia::Color::from_rgba8(224, 16, 0, 195);
    let blue = tiny_skia::Color::from_rgba8(0, 45, 255, 127);

    for (rects, color) in [(bboxes, red), (stroke_bboxes, blue)] {
        paint.set_color(color);

        for rect in rects {
            let path = tiny_skia::PathBuilder::from_rect(rect);
            pixmap.stroke_path(&path, &paint, &stroke, tf, None);
        }
    }
}

/// Collects bounding boxes and stroke bounding boxes for debugging output.
fn collect_bboxes(
    parent: &usvg::Group,
    bboxes: &mut Vec<usvg::Rect>,
    stroke_bboxes: &mut Vec<usvg::Rect>,
) {
    for node in parent.children() {
        if let usvg::Node::Group(group) = node {
            collect_bboxes(group, bboxes, stroke_bboxes);
        }

        let bbox = node.abs_bounding_box();
        let stroke_bbox = node.abs_stroke_bounding_box();

        if let Some(bbox) = bbox {
            bboxes.push(bbox);
        }

        if let Some(stroke_bbox) = stroke_bbox
            && bbox != Some(stroke_bbox)
        {
            stroke_bboxes.push(stroke_bbox);
        }
    }
}

/// The layout state of a node.
#[derive(Debug)]
struct LayoutState {
    style: taffy::Style,
    cache: taffy::Cache,
    unrounded: taffy::Layout,
    rounded: taffy::Layout,
    text: Option<TextLayout>,
}

/// The nodes of a scene as a tree that taffy can lay out.
#[derive(Debug)]
struct LayoutTree<'a, 'f> {
    nodes: &'a [Node],
    states: Vec<LayoutState>,
    fonts: &'f mut FontRegistry,
}

impl<'a, 'f> LayoutTree<'a, 'f> {
    fn new(nodes: &'a [Node], fonts: &'f mut FontRegistry) -> Self {
        let states = nodes
            .iter()
            .map(|node| LayoutState {
                style: node.style.to_taffy(),
                cache: taffy::Cache::new(),
                unrounded: taffy::Layout::with_order(0),
                rounded: taffy::Layout::with_order(0),
                text: None,
            })
            .collect();

        Self {
            nodes,
            states,
            fonts,
        }
    }

    /// Returns the laid out nodes with their text wrapped at their final width.
    fn into_nodes(self) -> Vec<LaidOutNode<'a>> {
        let fonts = self.fonts;

        self.nodes
            .iter()
            .zip(self.states)
            .map(|(node, state)| {
                let mut text = state.text;

                if let Some(text) = &mut text {
                    text.fit(state.unrounded.content_box_width(), fonts);
                }

                LaidOutNode::new(node, state.rounded, text)
            })
            .collect()
    }

    fn state(&self, node_id: taffy::NodeId) -> &LayoutState {
        &self.states[usize::from(node_id)]
    }

    fn state_mut(&mut self, node_id: taffy::NodeId) -> &mut LayoutState {
        &mut self.states[usize::from(node_id)]
    }

    fn style(&self, node_id: taffy::NodeId) -> &taffy::Style {
        &self.state(node_id).style
    }
}

/// Iterates over the children of a node.
#[derive(Debug)]
struct ChildIter<'a>(std::slice::Iter<'a, usize>);

impl Iterator for ChildIter<'_> {
    type Item = taffy::NodeId;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().copied().map(taffy::NodeId::from)
    }
}

impl TraversePartialTree for LayoutTree<'_, '_> {
    type ChildIter<'b>
        = ChildIter<'b>
    where
        Self: 'b;

    fn child_ids(&self, node_id: taffy::NodeId) -> Self::ChildIter<'_> {
        ChildIter(self.nodes[usize::from(node_id)].children.iter())
    }

    fn child_count(&self, node_id: taffy::NodeId) -> usize {
        self.nodes[usize::from(node_id)].children.len()
    }

    fn get_child_id(&self, node_id: taffy::NodeId, index: usize) -> taffy::NodeId {
        taffy::NodeId::from(self.nodes[usize::from(node_id)].children[index])
    }
}

impl TraverseTree for LayoutTree<'_, '_> {}

impl LayoutPartialTree for LayoutTree<'_, '_> {
    type CoreContainerStyle<'b>
        = &'b taffy::Style
    where
        Self: 'b;

    type CustomIdent = String;

    fn get_core_container_style(&self, node_id: taffy::NodeId) -> Self::CoreContainerStyle<'_> {
        self.style(node_id)
    }

    fn resolve_calc_value(&self, _val: *const (), _basis: f32) -> f32 {
        0.0
    }

    fn set_unrounded_layout(&mut self, node_id: taffy::NodeId, layout: &taffy::Layout) {
        self.state_mut(node_id).unrounded = *layout;
    }

    fn compute_child_layout(
        &mut self,
        node_id: taffy::NodeId,
        inputs: taffy::tree::LayoutInput,
    ) -> taffy::tree::LayoutOutput {
        compute_cached_layout(self, node_id, inputs, |tree, node_id, inputs| {
            let nodes = tree.nodes;
            let node = &nodes[usize::from(node_id)];
            let state = &mut tree.states[usize::from(node_id)];

            match &node.kind {
                NodeKind::Block => compute_block_layout(tree, node_id, inputs),
                NodeKind::Flex | NodeKind::Column | NodeKind::Row => {
                    compute_flexbox_layout(tree, node_id, inputs)
                }
                #[cfg(feature = "grid")]
                NodeKind::Grid => compute_grid_layout(tree, node_id, inputs),
                NodeKind::Text(meta) => {
                    let fonts = &mut *tree.fonts;
                    let text = &mut state.text;

                    compute_leaf_layout(
                        inputs,
                        &state.style,
                        |_val, _basis| 0.0,
                        |known_dimensions, available_space| {
                            // shaping requires a font
                            if text.is_none() && fonts.check_fonts_loaded() {
                                *text = Some(TextLayout::new(meta, &node.typography, fonts));
                            }

                            match text {
                                Some(text) => {
                                    text.measure(known_dimensions, available_space, fonts)
                                }
                                None => taffy::Size::ZERO,
                            }
                        },
                    )
                }
                NodeKind::Image(meta) => compute_leaf_layout(
                    inputs,
                    &state.style,
                    |_val, _basis| 0.0,
                    |known_dimensions, _available_space| meta.measure(known_dimensions),
                ),
            }
        })
    }
}

impl CacheTree for LayoutTree<'_, '_> {
    fn cache_get(
        &self,
        node_id: taffy::NodeId,
        known_dimensions: taffy::Size<Option<f32>>,
        available_space: taffy::Size<taffy::AvailableSpace>,
        run_mode: taffy::RunMode,
    ) -> Option<taffy::LayoutOutput> {
        self.state(node_id)
            .cache
            .get(known_dimensions, available_space, run_mode)
    }

    fn cache_store(
        &mut self,
        node_id: taffy::NodeId,
        known_dimensions: taffy::Size<Option<f32>>,
        available_space: taffy::Size<taffy::AvailableSpace>,
        run_mode: taffy::RunMode,
        layout_output: taffy::LayoutOutput,
    ) {
        self.state_mut(node_id).cache.store(
            known_dimensions,
            available_space,
            run_mode,
            layout_output,
        );
    }

    fn cache_clear(&mut self, node_id: taffy::NodeId) {
        self.state_mut(node_id).cache.clear();
    }
}

impl taffy::LayoutBlockContainer for LayoutTree<'_, '_> {
    type BlockContainerStyle<'b>
        = &'b taffy::Style
    where
        Self: 'b;

    type BlockItemStyle<'b>
        = &'b taffy::Style
    where
        Self: 'b;

    fn get_block_container_style(&self, node_id: taffy::NodeId) -> Self::BlockContainerStyle<'_> {
        self.style(node_id)
    }

    fn get_block_child_style(&self, child_node_id: taffy::NodeId) -> Self::BlockItemStyle<'_> {
        self.style(child_node_id)
    }
}

impl taffy::LayoutFlexboxContainer for LayoutTree<'_, '_> {
    type FlexboxContainerStyle<'b>
        = &'b taffy::Style
    where
        Self: 'b;

    type FlexboxItemStyle<'b>
        = &'b taffy::Style
    where
        Self: 'b;

    fn get_flexbox_container_style(
        &self,
        node_id: taffy::NodeId,
    ) -> Self::FlexboxContainerStyle<'_> {
        self.style(node_id)
    }

    fn get_flexbox_child_style(&self, child_node_id: taffy::NodeId) -> Self::FlexboxItemStyle<'_> {
        self.style(child_node_id)
    }
}

#[cfg(feature = "grid")]
impl taffy::LayoutGridContainer for LayoutTree<'_, '_> {
    type GridContainerStyle<'b>
        = &'b taffy::Style
    where
        Self: 'b;

    type GridItemStyle<'b>
        = &'b taffy::Style
    where
        Self: 'b;

    fn get_grid_container_style(&self, node_id: taffy::NodeId) -> Self::GridContainerStyle<'_> {
        self.style(node_id)
    }

    fn get_grid_child_style(&self, child_node_id: taffy::NodeId) -> Self::GridItemStyle<'_> {
        self.style(child_node_id)
    }
}

impl RoundTree for LayoutTree<'_, '_> {
    fn get_unrounded_layout(&self, node_id: taffy::NodeId) -> taffy::Layout {
        self.state(node_id).unrounded
    }

    fn set_final_layout(&mut self, node_id: taffy::NodeId, layout: &taffy::Layout) {
        self.state_mut(node_id).rounded = *layout;
    }
}
