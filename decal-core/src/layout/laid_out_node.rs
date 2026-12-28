use crate::{
    error::VectorizeError,
    layout::{
        Bounds,
        Node,
        NodeKind,
        RenderContext,
        TextLayout,
    },
    primitives::{
        Rect,
        has_area,
        write_matrix,
    },
    svg::{
        BorderShape,
        ClipPath,
        Iri,
        ResourceIri,
        RoundRect,
        ScaledRadii,
        Shape,
        compute_scaled_radii,
        write_clip_path,
    },
    utils::{
        ElementWriter,
        IsDefault,
    },
};
use std::fmt::Write;

/// The color of the debug outlines.
const OUTLINE_COLOR: &str = "#d6409f";
/// The color of the debug outlines of text nodes.
const TEXT_OUTLINE_COLOR: &str = "#00a2c7";

/// A node with its computed layout.
#[derive(Debug)]
pub(crate) struct LaidOutNode<'a> {
    pub(crate) node: &'a Node,
    /// The final layout of the node.
    pub(crate) layout: taffy::Layout,
    /// The transform of the node relative to its parent.
    transform: usvg::Transform,
    /// The corner radii of the node scaled to fit its box.
    radii: ScaledRadii,
    /// The shaped text of a text node.
    text: Option<TextLayout>,
}

impl<'a> LaidOutNode<'a> {
    /// Creates a laid out node.
    ///
    /// `text` is the shaped text of a text node wrapped at the width of the
    /// node.
    pub(crate) fn new(node: &'a Node, layout: taffy::Layout, text: Option<TextLayout>) -> Self {
        let taffy::Layout {
            location: taffy::Point { x, y },
            size: taffy::Size { width, height },
            ..
        } = layout;

        let transform = node
            .visual
            .transform
            .resolve((0.0, 0.0), (x, y), (width, height));
        let radii = compute_scaled_radii(node.visual.corner_radius, width, height);

        Self {
            node,
            layout,
            transform,
            radii,
            text,
        }
    }

    /// Returns the ids of the children of the node.
    pub(crate) fn children(&self) -> &'a [usize] {
        &self.node.children
    }

    /// Returns the transform of the node relative to its parent.
    pub(crate) fn local_transform(&self) -> usvg::Transform {
        self.transform
    }

    /// Returns `true` if nothing of the node can be seen because its transform
    /// is not valid or flattens it into a line or a point.
    pub(crate) fn is_collapsed(&self) -> bool {
        !has_area(self.transform)
    }

    /// Returns the box of the node in its local space.
    fn box_bounds(&self) -> Bounds {
        let taffy::Size { width, height } = self.layout.size;
        Bounds::from_ltrb(0.0, 0.0, width, height)
    }

    /// Returns the shape filled by the background of the node.
    fn shape(&self) -> RoundRect {
        let taffy::Size { width, height } = self.layout.size;
        RoundRect {
            width,
            height,
            radii: self.radii,
        }
    }

    /// Returns the area covered by the node and its subtree in the local
    /// space of its parent.
    pub(crate) fn subtree_bounds(&self, content: Bounds) -> Bounds {
        if self.node.visual.opacity.get() <= 0.0 || self.is_collapsed() {
            return Bounds::Empty;
        }

        let mut bounds = content;

        if self.node.should_clip() == (true, true)
            && let Bounds::Rect(rect) = self.box_bounds()
        {
            bounds = bounds.clip(rect);
        }

        // presets never draw past their reach and other filters can draw anywhere
        // inside their region
        if !self.node.visual.filter.is_default() {
            bounds = match self.node.visual.filter.preset_reach() {
                Some(reach) => bounds.outset(reach),
                None => Bounds::Unbounded,
            };
        }

        bounds.transform(self.local_transform())
    }

    /// Returns `true` if the node has a visible border.
    fn has_border(&self) -> bool {
        let taffy::Rect {
            top,
            right,
            bottom,
            left,
        } = self.layout.border;
        !self.node.visual.border.is_none() && (top + right + bottom + left) > 0.0
    }

    /// Opens the root SVG group for a block-level node.
    fn open_block_group<T>(&self, ctx: &mut RenderContext<T>) -> Result<(), VectorizeError>
    where
        T: Write,
    {
        let taffy::Size { width, height } = self.layout.size;
        // region of some filters depends on the size of the element
        let sized_filter = self.node.visual.filter.sized(width, height);
        let filter_iri = sized_filter
            .as_ref()
            .unwrap_or(&self.node.visual.filter)
            .iri();

        if let Some(filter) = sized_filter {
            ctx.add_resource(filter.into());
        }

        ElementWriter::new(ctx.out, "g")?
            .attr_if(
                "opacity",
                self.node.visual.opacity,
                self.node.visual.opacity != 1.0,
            )?
            .attr_if(
                "filter",
                (filter_iri.url(),),
                !self.node.visual.filter.is_default(),
            )?
            .attr_if(
                "style",
                (format_args!(
                    "mix-blend-mode:{}",
                    self.node.visual.blend_mode
                ),),
                !self.node.visual.blend_mode.is_default(),
            )?
            .write(|out| write_matrix(out, self.local_transform()))?
            .open()
            .map(|_| ())
            .map_err(Into::into)
    }

    /// Renders the backdrop layer, background, and border of the node.
    ///
    /// `backdrop` is the optional pattern filling the backdrop layer.
    pub(crate) fn render_box<T>(
        &self,
        ctx: &mut RenderContext<T>,
        backdrop: Option<Iri>,
    ) -> Result<(), VectorizeError>
    where
        T: Write,
    {
        if let Some(pattern) = backdrop {
            self.render_backdrop(ctx, pattern)?;
        }

        self.render_block_background(ctx)?;

        // text nodes do not draw a border
        if !matches!(self.node.kind, NodeKind::Text(_)) {
            self.render_block_border(ctx)?;
        }

        Ok(())
    }

    /// Renders the backdrop layer below the background of the node.
    fn render_backdrop<T>(
        &self,
        ctx: &mut RenderContext<T>,
        pattern: Iri,
    ) -> Result<(), VectorizeError>
    where
        T: Write,
    {
        ElementWriter::new(ctx.out, "path")?
            .write_attr("d", |out| self.shape().write_path(out))?
            .attr("fill", (pattern.url(),))?
            .close()
            .map_err(Into::into)
    }

    /// Renders the background fill of a block-level node.
    fn render_block_background<T>(&self, ctx: &mut RenderContext<T>) -> Result<(), VectorizeError>
    where
        T: Write,
    {
        self.node
            .visual
            .background
            .render(ctx, &self.shape(), |x, _| Ok(x), |x| Ok(x))
            .map_err(Into::into)
    }

    /// Renders the border of a block-level node if present.
    fn render_block_border<T>(&self, ctx: &mut RenderContext<T>) -> Result<(), VectorizeError>
    where
        T: Write,
    {
        if !self.has_border() {
            return Ok(());
        }

        let taffy::Size {
            width: w,
            height: h,
        } = self.layout.size;
        let visual = &self.node.visual;
        let shape = BorderShape::new(
            visual.border_style,
            (w, h),
            self.radii,
            Rect::from_taffy(self.layout.border),
            visual.border.has_only_colors(),
        )?;

        let mut clip_url = None;

        if let Some(marks) = shape.clip() {
            let clip = ClipPath::from_path(|out| out.write_str(marks))?;
            clip_url = Some((clip.iri().url(),));
            ctx.add_resource(clip.into());
        }

        visual
            .border
            .render(
                ctx,
                &shape,
                |layer, cached| {
                    let layer = if shape.is_ring() {
                        layer.attrs([("fill-rule", "evenodd"), ("clip-rule", "evenodd")])?
                    } else {
                        layer
                    };

                    // layers of paint stack share the clip of their group
                    layer.attr_if("clip-path", clip_url, !cached)
                },
                |group| group.attr("clip-path", clip_url),
            )
            .map_err(Into::into)
    }

    /// Opens a clipping group for the node when overflow clipping is required.
    fn open_block_clip<T>(
        &self,
        ctx: &mut RenderContext<T>,
        (clip_x, clip_y): (bool, bool),
    ) -> Result<(), VectorizeError>
    where
        T: Write,
    {
        if !clip_x && !clip_y {
            return Ok(());
        }

        let taffy::Size { width, height } = self.layout.size;
        let radius = self.radii;
        let border = Rect::from_taffy(self.layout.border);
        let clip = ClipPath::from_path(|out| {
            write_clip_path(
                out,
                width,
                height,
                radius,
                border,
                (clip_x, clip_y),
                ctx.scene_size,
            )
        })?;

        ElementWriter::new(ctx.out, "g")?
            .attr("clip-path", (clip.iri().url(),))?
            .open()?;

        ctx.add_resource(clip.into());

        Ok(())
    }

    /// Opens the overflow clip of the node if any.
    ///
    /// Returns `true` if a clipping group was opened.
    pub(crate) fn open_overflow_clip<T>(
        &self,
        ctx: &mut RenderContext<T>,
    ) -> Result<bool, VectorizeError>
    where
        T: Write,
    {
        self.open_block_clip(ctx, self.node.should_clip())?;
        Ok(self.node.is_clipped())
    }

    /// Renders the debug outline around the box of the node.
    ///
    /// `transform` is the transform of the node relative to the scene.
    pub(crate) fn render_outline<T>(
        &self,
        out: &mut T,
        transform: usvg::Transform,
    ) -> std::fmt::Result
    where
        T: Write,
    {
        let taffy::Size { width, height } = self.layout.size;
        let color = match self.node.kind {
            NodeKind::Text(_) => TEXT_OUTLINE_COLOR,
            _ => OUTLINE_COLOR,
        };

        ElementWriter::new(out, "rect")?
            .attrs([("width", width), ("height", height)])?
            .attrs([("fill", "none"), ("stroke", color)])?
            .write(|out| write_matrix(out, transform))?
            .close()
    }

    /// Closes the SVG groups opened for a block-level node.
    fn close_block_group<T>(
        &self,
        clipped: bool,
        ctx: &mut RenderContext<T>,
    ) -> Result<(), VectorizeError>
    where
        T: Write,
    {
        if clipped {
            ElementWriter::close_tag(ctx.out, "g")?;
        }

        ElementWriter::close_tag(ctx.out, "g").map_err(Into::into)
    }

    /// Starts SVG emission for the node.
    ///
    /// `backdrop` is the optional pattern filling the backdrop layer.
    ///
    /// Returns the area covered by the node without its children.
    pub(crate) fn pre_emit<T>(
        &self,
        ctx: &mut RenderContext<T>,
        backdrop: Option<Iri>,
    ) -> Result<Bounds, VectorizeError>
    where
        T: Write,
    {
        self.open_block_group(ctx)?;
        self.render_box(ctx, backdrop)?;

        let mut bounds = self.box_bounds();

        match &self.node.kind {
            NodeKind::Block | NodeKind::Flex | NodeKind::Column | NodeKind::Row => {
                self.open_overflow_clip(ctx)?;
            }

            #[cfg(feature = "grid")]
            NodeKind::Grid => {
                self.open_overflow_clip(ctx)?;
            }

            NodeKind::Text(text) => {
                let ink = text.render(ctx, self.text.as_ref(), self.layout.size)?;
                bounds = bounds.union(ink);
                self.close_block_group(false, ctx)?;
            }

            NodeKind::Image(image) => {
                let has_radius = self.node.has_radius();

                self.open_block_clip(ctx, (has_radius, has_radius))?;
                image.render(ctx, self.layout)?;
                self.close_block_group(has_radius, ctx)?;

                // inline markup can draw outside the box
                if image.source.as_href().is_none() {
                    bounds = Bounds::Unbounded;
                }
            }

            NodeKind::Path(path) => {
                path.render(ctx)?;
                bounds = bounds.union(path.ink_bounds());
                self.close_block_group(false, ctx)?;
            }
        }

        Ok(bounds)
    }

    /// Ends SVG emission for the node.
    pub(crate) fn post_emit<T>(&self, ctx: &mut RenderContext<T>) -> Result<(), VectorizeError>
    where
        T: Write,
    {
        match &self.node.kind {
            NodeKind::Block | NodeKind::Flex | NodeKind::Column | NodeKind::Row => {
                self.close_block_group(self.node.is_clipped(), ctx)?;
            }

            #[cfg(feature = "grid")]
            NodeKind::Grid => {
                self.close_block_group(self.node.is_clipped(), ctx)?;
            }

            NodeKind::Text(_) | NodeKind::Image(_) | NodeKind::Path(_) => {}
        }

        Ok(())
    }
}
