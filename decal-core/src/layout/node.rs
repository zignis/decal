use crate::{
    builders::NodeData,
    error::VectorizeError,
    layout::{
        Appearance,
        Bounds,
        ImageMeta,
        LayoutStyle,
        RenderContext,
        TextLayout,
        TextMeta,
        Typography,
    },
    primitives::{
        Rect,
        write_matrix,
    },
    svg::{
        ClipPath,
        Iri,
        Resource,
        ResourceIri,
        ScaledRadii,
        compute_scaled_radii,
        write_border_path,
        write_clip_path,
        write_fill_path,
    },
    utils::{
        ElementWriter,
        IsDefault,
    },
};
use std::fmt::Write;

#[derive(Debug, Clone)]
pub(crate) enum NodeKind {
    Block,
    Flex,
    Column,
    Row,
    #[cfg(feature = "grid")]
    Grid,
    Text(Box<TextMeta>),
    Image(ImageMeta),
}

impl NodeKind {
    pub(crate) fn is_atomic(&self) -> bool {
        matches!(self, NodeKind::Text(_) | NodeKind::Image(_))
    }
}

/// The single node in the scene graph.
#[derive(Debug, Clone)]
pub struct Node {
    pub(crate) kind: NodeKind,
    pub(crate) style: LayoutStyle,
    pub(crate) visual: Appearance,
    pub(crate) children: Vec<usize>,
    pub(crate) resources: Vec<Resource>,
    pub(crate) typography: Typography,
}

impl Node {
    /// Creates a new [`Node`] from the builder state.
    pub(crate) fn new(kind: NodeKind, data: NodeData) -> Self {
        let mut style = data.style;
        if data.hidden {
            style.display = taffy::Display::None;
        }

        Self {
            kind,
            style,
            visual: data.visual,
            children: Vec::new(),
            resources: data.resources,
            typography: data.typography,
        }
    }

    /// Returns `true` if the node and its subtree are emitted.
    pub(crate) fn is_painted(&self) -> bool {
        self.visual.visible && self.style.display != taffy::Display::None
    }

    /// Returns `true` if the node and its subtree can be seen.
    pub(crate) fn is_drawn(&self) -> bool {
        self.is_painted() && self.visual.opacity > 0.0
    }

    /// Returns the position of a child among the children of the node.
    pub(crate) fn child_index(&self, id: usize) -> Option<usize> {
        self.children.iter().position(|&child| child == id)
    }

    /// Returns `true` if any corner radius is non-zero.
    fn has_radius(&self) -> bool {
        let radius = self.visual.corner_radius;
        !radius.top_left.is_zero()
            || !radius.top_right.is_zero()
            || !radius.bottom_left.is_zero()
            || !radius.bottom_right.is_zero()
    }

    /// Determines whether clipping should be applied on each axis.
    fn should_clip(&self) -> (bool, bool) {
        let clip_x = self.style.overflow.x == taffy::Overflow::Hidden;
        let clip_y = self.style.overflow.y == taffy::Overflow::Hidden;
        (clip_x, clip_y)
    }

    /// Returns `true` if the overflow of the node is clipped on any axis.
    fn is_clipped(&self) -> bool {
        let (clip_x, clip_y) = self.should_clip();
        clip_x || clip_y
    }
}

/// A node with its computed layout.
#[derive(Debug)]
pub(crate) struct LaidOutNode<'a> {
    pub(crate) node: &'a Node,
    /// The final layout of the node.
    pub(crate) layout: taffy::Layout,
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
        let radii = compute_scaled_radii(
            node.visual.corner_radius,
            layout.size.width,
            layout.size.height,
        );

        Self {
            node,
            layout,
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
        let taffy::Layout {
            location: taffy::Point { x, y },
            size: taffy::Size { width, height },
            ..
        } = self.layout;

        self.node
            .visual
            .transform
            .resolve((0.0, 0.0), (x, y), (width, height))
    }

    /// Returns the box of the node in its local space.
    fn box_bounds(&self) -> Bounds {
        let taffy::Size { width, height } = self.layout.size;
        Bounds::from_ltrb(0.0, 0.0, width, height)
    }

    /// Returns the area covered by the node and its subtree in the local
    /// space of its parent.
    pub(crate) fn subtree_bounds(&self, content: Bounds) -> Bounds {
        if self.node.visual.opacity <= 0.0 {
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
                (format_args!("url(#{filter_iri})"),),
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
        let taffy::Size {
            width: w,
            height: h,
        } = self.layout.size;

        ElementWriter::new(ctx.out, "path")?
            .write_attr("d", |out| write_fill_path(out, w, h, self.radii))?
            .attr("fill", (format_args!("url(#{pattern})"),))?
            .close()
            .map_err(Into::into)
    }

    /// Renders the background fill of a block-level node.
    fn render_block_background<T>(&self, ctx: &mut RenderContext<T>) -> Result<(), VectorizeError>
    where
        T: Write,
    {
        let taffy::Size {
            width: w,
            height: h,
        } = self.layout.size;
        let radius = self.radii;

        self.node
            .visual
            .background
            .render(
                ctx,
                |out| write_fill_path(out, w, h, radius),
                |out| write_fill_path(out, w, h, radius),
                |x, _| Ok(x),
                |x| Ok(x),
            )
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
        let border = Rect::from(self.layout.border);

        self.node
            .visual
            .border
            .render(
                ctx,
                |out| write_border_path(out, w, h, self.radii, border),
                |out| write_border_path(out, w, h, self.radii, border),
                |layer, _| layer.attrs([("fill-rule", "evenodd"), ("clip-rule", "evenodd")]),
                |x| Ok(x),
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
        let border = Rect::from(self.layout.border);
        let clip = ClipPath::build(|out| {
            ElementWriter::new(out, "path")?
                .write_attr("d", |out| {
                    write_clip_path(
                        out,
                        width,
                        height,
                        radius,
                        border,
                        clip_x,
                        clip_y,
                        ctx.scene_size,
                    )
                })?
                .close()
        })?;

        ElementWriter::new(ctx.out, "g")?
            .attr("clip-path", (format_args!("url(#{})", clip.iri()),))?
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

    /// Closes the SVG groups opened for a block-level node.
    fn close_block_group<T>(clipped: bool, ctx: &mut RenderContext<T>) -> Result<(), VectorizeError>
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
            //
            #[cfg(feature = "grid")]
            NodeKind::Grid => {
                self.open_overflow_clip(ctx)?;
            }
            //
            NodeKind::Text(text) => {
                let ink = text.render(ctx, self.text.as_ref(), self.layout.size)?;
                bounds = bounds.union(ink);
                Self::close_block_group(false, ctx)?;
            }
            //
            NodeKind::Image(image) => {
                let has_radius = self.node.has_radius();

                self.open_block_clip(ctx, (has_radius, has_radius))?;
                image.render(ctx, self.layout)?;
                Self::close_block_group(has_radius, ctx)?;

                // inline markup can draw outside the box
                if image.source.as_href().is_none() {
                    bounds = Bounds::Unbounded;
                }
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
                Self::close_block_group(self.node.is_clipped(), ctx)?;
            }
            //
            #[cfg(feature = "grid")]
            NodeKind::Grid => {
                Self::close_block_group(self.node.is_clipped(), ctx)?;
            }
            //
            NodeKind::Text(_) | NodeKind::Image(_) => {}
        }

        Ok(())
    }
}
