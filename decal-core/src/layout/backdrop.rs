use crate::{
    error::VectorizeError,
    filters::FilterRegion,
    layout::{
        Bounds,
        LaidOutNode,
        LaidOutScene,
        Node,
        ROOT_ID,
        RenderContext,
    },
    primitives::{
        Pattern,
        PatternUnits,
        Size,
        write_matrix,
    },
    svg::{
        ClipPath,
        Fragment,
        Iri,
        ResourceIri,
        write_use,
    },
    utils::{
        ElementWriter,
        IsDefault,
    },
};
use hashbrown::HashMap;
use std::fmt::Write;

/// The minimum distance the backdrop extends past the edges of a node so that
/// anti-aliased edges sample the backdrop instead of the wrapped pattern.
const MIN_MARGIN: f32 = 2.0;

/// The columns and rows of the mirrored copies in a ring around a node.
const RING: [i32; 3] = [-1, 0, 1];

/// The columns and rows of the mirrored copies repeated by a pattern.
const BLOCK: [i32; 2] = [-1, 0];

/// A node on the path from a backdrop root to a node with the backdrop.
#[derive(Debug)]
struct Level {
    /// The id of the node.
    id: usize,
    /// The number of children painted before the next node on the path.
    preceding: usize,
    /// The area seen through the node with the backdrop.
    area: Bounds,
}

/// Defines how the backdrop of a node is drawn.
#[derive(Debug)]
struct Plan {
    /// The levels from the backdrop root to the parent of the node.
    levels: Vec<Level>,
    /// Maps the local space of backdrop root to local space of node.
    inverse: usvg::Transform,
    /// The area covered by the backdrop.
    region: usvg::Rect,
    /// Whether the edges of the backdrop are mirrored.
    mirror: bool,
    /// The pattern filling the backdrop layer once drawn.
    pattern: Option<Iri>,
}

/// The backdrops of a scene.
#[derive(Debug, Default)]
pub(crate) struct Backdrops {
    /// The plans of the nodes that draw a backdrop (keyed by node id).
    plans: HashMap<usize, Plan>,
    /// The area covered by each subtree emitted so far (indexed by node id).
    bounds: Vec<Bounds>,
}

impl Backdrops {
    /// Plans the backdrops of a scene with a computed layout.
    ///
    /// Returns `None` if no node draws a backdrop.
    pub(crate) fn plan(scene: &LaidOutScene, viewport: Size<f32>) -> Option<Self> {
        let nodes = scene.nodes();
        let has_backdrop = nodes
            .iter()
            .any(|node| !node.node.visual.backdrop_filter.is_empty());

        if !has_backdrop {
            return None;
        }

        let mut backdrops = Self {
            bounds: vec![Bounds::Empty; nodes.len()],
            ..Self::default()
        };
        backdrops.visit(nodes, ROOT_ID, &mut Vec::new(), viewport);

        // nodes with a backdrop may still draw nothing
        if backdrops.plans.is_empty() {
            return None;
        }

        Some(backdrops)
    }

    /// Plans the backdrops of a node and its subtree in paint order.
    ///
    /// `ancestors` holds the ids of the ancestors of the node starting at the
    /// scene root.
    fn visit(
        &mut self,
        nodes: &[LaidOutNode],
        id: usize,
        ancestors: &mut Vec<usize>,
        viewport: Size<f32>,
    ) {
        let node = &nodes[id];

        if !node.node.is_drawn() {
            return;
        }

        if let Some(plan) = plan_node(nodes, id, ancestors, viewport) {
            self.plans.insert(id, plan);
        }

        ancestors.push(id);

        for &child in node.children() {
            self.visit(nodes, child, ancestors, viewport);
        }

        ancestors.pop();
    }

    /// Records the area covered by an emitted node and its subtree.
    ///
    /// `own` is the area covered by the node without its children.
    pub(crate) fn record(&mut self, node: &LaidOutNode, id: usize, own: Bounds) {
        let mut content = own;

        for &child in node.children() {
            content = content.union(self.bounds[child]);
        }

        self.bounds[id] = node.subtree_bounds(content);
    }

    /// Returns the pattern filling the backdrop layer of a node if it has been
    /// drawn.
    fn pattern(&self, id: usize) -> Option<Iri> {
        self.plans.get(&id)?.pattern
    }

    /// Draws the backdrop of a node and stores its pattern.
    fn render<T>(
        &mut self,
        ctx: &mut RenderContext<T>,
        id: usize,
    ) -> Result<Option<Iri>, VectorizeError>
    where
        T: Write,
    {
        let Some(plan) = self.plans.get(&id) else {
            return Ok(None);
        };

        let node = ctx.scene.node(id);
        let source = self.render_source(ctx, node, plan)?;
        let pattern = backdrop_pattern(ctx, node, plan, source)?;

        if let Some(plan) = self.plans.get_mut(&id) {
            plan.pattern = Some(pattern);
        }

        Ok(Some(pattern))
    }

    /// Draws everything the backdrop root painted before a node.
    ///
    /// Returns the IRI of the fragment.
    fn render_source<T>(
        &self,
        ctx: &mut RenderContext<T>,
        node: &LaidOutNode,
        plan: &Plan,
    ) -> Result<Iri, VectorizeError>
    where
        T: Write,
    {
        // mirrored copies of the source meet at the edges of the node
        let clip = if plan.mirror {
            Some(box_clip(node)?)
        } else {
            None
        };

        let mut markup = String::new();
        let mut source_ctx = RenderContext {
            scene: ctx.scene,
            out: &mut markup,
            fonts: &mut *ctx.fonts,
            resources: &mut *ctx.resources,
            scene_size: ctx.scene_size,
            backdrops: None,
        };

        if let Some(clip) = &clip {
            ElementWriter::new(source_ctx.out, "g")?
                .attr("clip-path", (format_args!("url(#{})", clip.iri()),))?
                .open()?;
        }

        ElementWriter::new(source_ctx.out, "g")?
            .write(|out| write_matrix(out, plan.inverse))?
            .open()?;
        self.render_levels(&mut source_ctx, &plan.levels)?;
        ElementWriter::close_tag(source_ctx.out, "g")?;

        if clip.is_some() {
            ElementWriter::close_tag(source_ctx.out, "g")?;
        }

        if let Some(clip) = clip {
            ctx.add_resource(clip.into());
        }

        let fragment = Fragment::new(markup);
        let iri = fragment.iri();
        ctx.add_resource(fragment.into());

        Ok(iri)
    }

    /// Draws each level of the path from the backdrop root; the box of the
    /// level's node and the children painted before the next level.
    ///
    /// # Note
    /// Only the box paint of the backdrop root is drawn and its effects are
    /// ignored. Nodes below the backdrop root have no effects other than a
    /// transform.
    fn render_levels<T>(
        &self,
        ctx: &mut RenderContext<T>,
        levels: &[Level],
    ) -> Result<(), VectorizeError>
    where
        T: Write,
    {
        let Some((level, rest)) = levels.split_first() else {
            return Ok(());
        };

        let scene = ctx.scene;
        let node = scene.node(level.id);
        node.render_box(ctx, self.pattern(level.id))?;
        let clipped = node.open_overflow_clip(ctx)?;

        for &child in &node.children()[..level.preceding] {
            self.emit_culled(ctx, child, level.area)?;
        }

        if let Some(next) = rest.first() {
            ElementWriter::new(ctx.out, "g")?
                .write(|out| write_matrix(out, scene.node(next.id).local_transform()))?
                .open()?;
            self.render_levels(ctx, rest)?;
            ElementWriter::close_tag(ctx.out, "g")?;
        }

        if clipped {
            ElementWriter::close_tag(ctx.out, "g")?;
        }

        Ok(())
    }

    /// Emits an already emitted subtree again (skipping the parts that do not
    /// overlap the area).
    ///
    /// `area` is in the local space of the parent of the subtree.
    fn emit_culled<T>(
        &self,
        ctx: &mut RenderContext<T>,
        id: usize,
        area: Bounds,
    ) -> Result<(), VectorizeError>
    where
        T: Write,
    {
        let node = ctx.scene.node(id);

        if !node.node.is_painted() || !self.bounds[id].intersects(area) {
            return Ok(());
        }

        // a filter can move the content of children into the area
        let child_area = match node.local_transform().invert() {
            Some(inverse) if inverse.is_valid() && node.node.visual.filter.is_default() => {
                area.transform(inverse)
            }
            _ => Bounds::Unbounded,
        };

        node.pre_emit(ctx, self.pattern(id))?;

        for &child in node.children() {
            self.emit_culled(ctx, child, child_area)?;
        }

        node.post_emit(ctx)
    }
}

/// Draws the backdrop of a node if any.
///
/// Returns the IRI of the pattern filling the backdrop layer of the node.
pub(crate) fn render_backdrop<T>(
    ctx: &mut RenderContext<T>,
    id: usize,
) -> Result<Option<Iri>, VectorizeError>
where
    T: Write,
{
    // detached so that backdrop can be drawn with the ctx
    let Some(backdrops) = ctx.backdrops.take() else {
        return Ok(None);
    };

    let pattern = backdrops.render(ctx, id);
    ctx.backdrops = Some(backdrops);
    pattern
}

/// Plans the backdrop of a node.
///
/// `ancestors` holds the ids of the ancestors of the node starting at the scene
/// root.
///
/// Returns `None` if the node does not draw a backdrop.
fn plan_node(
    nodes: &[LaidOutNode],
    id: usize,
    ancestors: &[usize],
    viewport: Size<f32>,
) -> Option<Plan> {
    let node = &nodes[id];
    let filter = &node.node.visual.backdrop_filter;
    let taffy::Size { width, height } = node.layout.size;

    // scene root / an opaque background covers the backdrop
    if filter.is_empty()
        || ancestors.is_empty()
        || width <= 0.0
        || height <= 0.0
        || node.node.visual.background.is_opaque()
    {
        return None;
    }

    let (top, right, bottom, left) = filter.reach(width, height, viewport).tuple();
    let margin = |reach: f32| reach.max(MIN_MARGIN);
    let region = usvg::Rect::from_ltrb(
        -margin(left),
        -margin(top),
        width + margin(right),
        height + margin(bottom),
    )?;

    // effects reaching outside the node see mirrored edges
    let mirror = top > 0.0 || right > 0.0 || bottom > 0.0 || left > 0.0;
    // mirrored copies only show the box of the node
    let seen = if mirror {
        Bounds::from_ltrb(0.0, 0.0, width, height)
    } else {
        Bounds::Rect(region)
    };

    // nearest ancestor that isolates its content or the scene root
    let root = ancestors
        .iter()
        .rposition(|&ancestor| nodes[ancestor].node.is_backdrop_root())
        .unwrap_or(0);

    // walks up from node carrying transform from local space of node to local space
    // of each ancestor
    let mut levels = Vec::with_capacity(ancestors.len() - root);
    let mut transform = usvg::Transform::identity();
    let mut next = id;

    for &ancestor in ancestors[root..].iter().rev() {
        transform = nodes[next].local_transform().pre_concat(transform);
        levels.push(Level {
            id: ancestor,
            preceding: nodes[ancestor].node.child_index(next).unwrap_or(0),
            area: seen.transform(transform),
        });
        next = ancestor;
    }

    levels.reverse();
    let inverse = transform.invert()?;

    // a 0 scale inverts to infinite values instead of failing
    if !inverse.is_valid() {
        return None;
    }

    Some(Plan {
        levels,
        inverse,
        region,
        mirror,
        pattern: None,
    })
}

impl Node {
    /// Returns `true` if the node isolates its content; the backdrops of its
    /// descendants stop at it.
    fn is_backdrop_root(&self) -> bool {
        let visual = &self.visual;
        visual.opacity != 1.0
            || !visual.filter.is_default()
            || !visual.blend_mode.is_default()
            || !visual.backdrop_filter.is_empty()
    }
}

/// Builds a clip path covering the box of a node. The edges are crisp so
/// that mirrored copies meet without seams.
fn box_clip(node: &LaidOutNode) -> Result<ClipPath, std::fmt::Error> {
    let taffy::Size { width, height } = node.layout.size;
    ClipPath::build(|out| {
        ElementWriter::new(out, "rect")?
            .attrs([("width", width), ("height", height)])?
            .attr("shape-rendering", "crispEdges")?
            .close()
    })
}

/// Builds the pattern filling the backdrop layer of a node.
///
/// Returns the IRI of the pattern.
fn backdrop_pattern<T>(
    ctx: &mut RenderContext<T>,
    node: &LaidOutNode,
    plan: &Plan,
    source: Iri,
) -> Result<Iri, std::fmt::Error>
where
    T: Write,
{
    let region = plan.region;
    let filter = node
        .node
        .visual
        .backdrop_filter
        .with_user_region(FilterRegion::user_space(
            region.x(),
            region.y(),
            region.width(),
            region.height(),
        ));
    let filter_iri = filter.iri();

    let mut content = String::new();

    // content of a pattern starts at the origin of its tile
    ElementWriter::new(&mut content, "g")?
        .write(|out| {
            write_matrix(
                out,
                usvg::Transform::from_translate(-region.x(), -region.y()),
            )
        })?
        .attr("filter", (format_args!("url(#{filter_iri})"),))?
        .content(|out| write_filter_input(out, ctx, node, plan, source))?
        .close()?;

    let pattern = tile_pattern(
        content,
        region.x(),
        region.y(),
        region.width(),
        region.height(),
    );
    let iri = pattern.iri();

    ctx.add_resource(filter.into());
    ctx.add_resource(pattern.into());

    Ok(iri)
}

/// Writes the input of a backdrop filter.
fn write_filter_input<T, W>(
    out: &mut T,
    ctx: &mut RenderContext<W>,
    node: &LaidOutNode,
    plan: &Plan,
    source: Iri,
) -> std::fmt::Result
where
    T: Write,
    W: Write,
{
    if !plan.mirror {
        return write_use(out, source, usvg::Transform::identity());
    }

    let taffy::Size { width, height } = node.layout.size;
    let region = plan.region;

    // margins up to the size of the node are covered by a ring of copies
    if region.left() >= -width
        && region.top() >= -height
        && region.right() <= 2.0 * width
        && region.bottom() <= 2.0 * height
    {
        return write_mirrored(out, source, width, height, &RING);
    }

    // wider margins are covered by a pattern repeating a block of copies
    let mut content = String::new();

    ElementWriter::new(&mut content, "g")?
        .write(|out| write_matrix(out, usvg::Transform::from_translate(width, height)))?
        .content(|out| write_mirrored(out, source, width, height, &BLOCK))?
        .close()?;

    let block = tile_pattern(content, -width, -height, 2.0 * width, 2.0 * height);

    ElementWriter::new(out, "rect")?
        .attrs([
            ("x", region.x()),
            ("y", region.y()),
            ("width", region.width()),
            ("height", region.height()),
        ])?
        .attr("fill", (format_args!("url(#{})", block.iri()),))?
        .close()?;

    ctx.add_resource(block.into());

    Ok(())
}

/// Writes copies of the source of a backdrop at the given columns and rows.
fn write_mirrored<T>(
    out: &mut T,
    source: Iri,
    width: f32,
    height: f32,
    indices: &[i32],
) -> std::fmt::Result
where
    T: Write,
{
    for &row in indices {
        let (sy, ty) = copy_placement(row, height);

        for &column in indices {
            let (sx, tx) = copy_placement(column, width);
            write_use(
                out,
                source,
                usvg::Transform::from_row(sx, 0.0, 0.0, sy, tx, ty),
            )?;
        }
    }

    Ok(())
}

/// Returns the scale and translation placing the copy with the given index
/// along an axis. Copy `i` covers `i * size` to `(i + 1) * size`.
fn copy_placement(index: i32, size: f32) -> (f32, f32) {
    if index % 2 == 0 {
        (1.0, index as f32 * size)
    } else {
        (-1.0, (index + 1) as f32 * size)
    }
}

/// Creates a pattern with a tile at the given position in user space units.
fn tile_pattern(content: String, x: f32, y: f32, width: f32, height: f32) -> Pattern {
    Pattern::new(content)
        .pattern_units(PatternUnits::UserSpaceOnUse)
        .x(x)
        .y(y)
        .width(width)
        .height(height)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        builders::{
            Block,
            Row,
        },
        capabilities::{
            Background,
            Clipping,
            Dimensions,
            Drawable,
            FilterEffects,
            Margin,
            Opacity,
            Padding,
            Transformation,
        },
        filters::Filter,
        layout::{
            Engine,
            EngineOptions,
            FontRegistry,
            RasterizeOptions,
            Scene,
            VectorizeOptions,
        },
        primitives::{
            Color,
            Transform,
        },
        svg::Resources,
    };

    const BLUE: Color = Color::rgb(62, 99, 221);

    fn panel() -> Block {
        Block::new().size((40, 30))
    }

    fn plan_laid_out(scene: &LaidOutScene) -> Option<Backdrops> {
        let size = Size::from(scene.node(ROOT_ID).layout.size);
        Backdrops::plan(scene, size)
    }

    fn plan(scene: &Scene) -> Option<Backdrops> {
        plan_laid_out(&LaidOutScene::new(scene, &mut FontRegistry::new()))
    }

    fn level_ids(plan: &Plan) -> Vec<(usize, usize)> {
        plan.levels
            .iter()
            .map(|level| (level.id, level.preceding))
            .collect()
    }

    /// Asserts that the pixels inside the box away from its edges are all
    /// opaque and equal.
    fn assert_uniform(pixmap: &tiny_skia::Pixmap, (x, y, w, h): (f32, f32, f32, f32), scale: f32) {
        let x0 = (x * scale).ceil() as u32 + 1;
        let y0 = (y * scale).ceil() as u32 + 1;
        let x1 = ((x + w) * scale).floor() as u32 - 1;
        let y1 = ((y + h) * scale).floor() as u32 - 1;
        let first = pixmap.pixel(x0, y0).unwrap();

        assert_eq!(first.alpha(), 255);

        for y in y0..y1 {
            for x in x0..x1 {
                assert_eq!(pixmap.pixel(x, y).unwrap(), first, "pixel at ({x}, {y})");
            }
        }
    }

    #[test]
    fn plans_nothing_without_backdrops() {
        let mut scene = Scene::new(Row::new().finish());
        scene.append_child(scene.root_id(), panel().finish());
        assert!(plan(&scene).is_none());
    }

    #[test]
    fn sees_children_painted_before_the_node() {
        let mut scene = Scene::new(Row::new().finish());
        let root = scene.root_id();
        scene.append_child(root, panel().finish());
        let node =
            usize::from(scene.append_child(root, panel().backdrop_fx(Filter::blur(2.0)).finish()));
        scene.append_child(root, panel().finish());

        let backdrops = plan(&scene).unwrap();
        let plan = &backdrops.plans[&node];

        assert_eq!(level_ids(plan), [(0, 1)]);
        // box of the node placed after the first panel
        assert_eq!(
            plan.levels[0].area,
            Bounds::from_ltrb(40.0, 0.0, 80.0, 30.0)
        );
    }

    #[test]
    fn stops_at_isolating_ancestors() {
        let mut scene = Scene::new(Row::new().finish());
        let root = scene.root_id();
        scene.append_child(root, panel().finish());
        let group = scene.append_child(root, Row::new().opacity(0.5).finish());
        scene.append_child(group, panel().finish());
        let node =
            usize::from(scene.append_child(group, panel().backdrop_fx(Filter::blur(2.0)).finish()));

        let backdrops = plan(&scene).unwrap();

        assert_eq!(
            level_ids(&backdrops.plans[&node]),
            [(usize::from(group), 1)]
        );
    }

    #[test]
    fn passes_through_ancestors_without_effects() {
        let mut scene = Scene::new(Row::new().finish());
        let root = scene.root_id();
        scene.append_child(root, panel().finish());
        let parent = scene.append_child(root, Row::new().padding(5).finish());
        let node = usize::from(
            scene.append_child(parent, panel().backdrop_fx(Filter::blur(2.0)).finish()),
        );

        let backdrops = plan(&scene).unwrap();
        let plan = &backdrops.plans[&node];

        assert_eq!(level_ids(plan), [(0, 1), (usize::from(parent), 0)]);
        // parent is placed after the first panel; node is inset by the padding of
        // the parent
        assert_eq!(plan.inverse, usvg::Transform::from_translate(-45.0, -5.0));
    }

    #[test]
    fn skips_nodes_that_cannot_show_a_backdrop() {
        let filter = || Filter::blur(2.0);
        let cases = [
            panel().backdrop_fx(filter()).background(BLUE).finish(),
            panel().backdrop_fx(filter()).size((0, 30)).finish(),
            panel().backdrop_fx(filter()).opacity(0.0).finish(),
            panel()
                .backdrop_fx(filter())
                .transform(Transform::new().scale(0.0))
                .finish(),
            panel().backdrop_fx(Filter::new(|_| {})).finish(),
        ];

        for (index, node) in cases.into_iter().enumerate() {
            let mut scene = Scene::new(Row::new().finish());
            scene.append_child(scene.root_id(), node);
            assert!(plan(&scene).is_none(), "case {index}");
        }

        // nothing is painted behind the scene root
        let scene = Scene::new(panel().backdrop_fx(filter()).finish());
        assert!(plan(&scene).is_none());
    }

    #[test]
    fn mirrors_filters_that_reach_outside_the_node() {
        let mut scene = Scene::new(Row::new().finish());
        let root = scene.root_id();
        let blur =
            usize::from(scene.append_child(root, panel().backdrop_fx(Filter::blur(2.0)).finish()));
        let gray = usize::from(
            scene.append_child(root, panel().backdrop_fx(Filter::grayscale(1.0)).finish()),
        );

        let backdrops = plan(&scene).unwrap();
        let blur = &backdrops.plans[&blur];
        let gray = &backdrops.plans[&gray];

        assert!(blur.mirror);
        assert_eq!(
            blur.region,
            usvg::Rect::from_ltrb(-6.0, -6.0, 46.0, 36.0).unwrap()
        );
        assert!(!gray.mirror);
        assert_eq!(
            gray.region,
            usvg::Rect::from_ltrb(-2.0, -2.0, 42.0, 32.0).unwrap()
        );
    }

    #[test]
    fn draws_backdrops_below_the_background() {
        let mut scene = Scene::new(Row::new().background(BLUE).finish());
        let root = scene.root_id();
        scene.append_child(root, panel().background(Color::rgb(255, 0, 0)).finish());
        scene.append_child(
            root,
            panel()
                .margin_left(-10)
                .background(Color::rgba(255, 255, 255, 0.5))
                .backdrop_fx(Filter::blur(2.0))
                .finish(),
        );

        let (svg, _) = Engine::new(EngineOptions::default())
            .vectorize(&scene, &VectorizeOptions::default())
            .unwrap();
        let (body, defs) = svg.split_once("<defs>").unwrap();

        // overlapped panel is drawn in place and in backdrop
        assert!(!body.contains("<use"));
        assert_eq!(svg.matches(r#"fill="rgb(255,0,0)""#).count(), 2);

        let backdrop = body.find(r#"fill="url(#"#).unwrap();
        let background = body.find(r#"fill="rgba(255,255,255,0.502)""#).unwrap();

        assert!(backdrop < background);
        assert!(defs.contains(r#"<pattern id=""#));
        assert!(defs.contains(r#"patternUnits="userSpaceOnUse""#));
        assert!(defs.contains(r#"<filter x="-6" y="-6" width="52" height="42" id=""#));
        assert!(defs.contains(r#"shape-rendering="crispEdges""#));
    }

    #[test]
    fn draws_only_what_the_node_can_see() {
        let mut scene = Scene::new(Row::new().finish());
        let root = scene.root_id();
        scene.append_child(root, panel().background(Color::rgb(255, 0, 0)).finish());
        scene.append_child(root, panel().background(Color::rgb(0, 255, 0)).finish());
        scene.append_child(root, panel().backdrop_fx(Filter::grayscale(1.0)).finish());

        let (svg, _) = Engine::new(EngineOptions::default())
            .vectorize(&scene, &VectorizeOptions::default())
            .unwrap();

        // only neighbor of node is drawn again
        assert_eq!(svg.matches(r#"fill="rgb(255,0,0)""#).count(), 1);
        assert_eq!(svg.matches(r#"fill="rgb(0,255,0)""#).count(), 2);
    }

    #[test]
    fn records_subtree_bounds() {
        let mut scene = Scene::new(Row::new().padding(10).finish());
        let root = scene.root_id();
        let blurred = scene.append_child(root, panel().fx(Filter::blur(2.0)).finish());
        let clipped =
            scene.append_child(root, Row::new().size((20, 20)).overflow_hidden().finish());
        scene.append_child(clipped, Block::new().size((100, 100)).finish());
        let noise = Filter::new(|ctx| {
            ctx.turbulence().finish();
        });
        let custom = scene.append_child(root, panel().fx(noise).finish());
        scene.append_child(root, panel().backdrop_fx(Filter::blur(2.0)).finish());

        let mut fonts = FontRegistry::new();
        let laid_out = LaidOutScene::new(&scene, &mut fonts);
        let mut backdrops = plan_laid_out(&laid_out).unwrap();
        let mut ctx = RenderContext {
            scene: &laid_out,
            out: &mut String::new(),
            fonts: &mut fonts,
            resources: &mut Resources::default(),
            scene_size: Size::from_values(0.0, 0.0),
            backdrops: Some(&mut backdrops),
        };
        laid_out.emit_node(&mut ctx, ROOT_ID).unwrap();

        let bounds = |id| backdrops.bounds[usize::from(id)];

        // a blur reaches past the box
        assert_eq!(bounds(blurred), Bounds::from_ltrb(4.0, 4.0, 56.0, 46.0));
        // overflow is clipped to the box
        assert_eq!(bounds(clipped), Bounds::from_ltrb(50.0, 10.0, 70.0, 30.0));
        // custom filters can draw anywhere
        assert_eq!(bounds(custom), Bounds::Unbounded);
    }

    #[test]
    fn filters_the_backdrop() {
        let mut scene = Scene::new(
            Row::new()
                .padding(10)
                .background(Color::rgb(255, 0, 0))
                .finish(),
        );
        scene.append_child(
            scene.root_id(),
            panel().backdrop_fx(Filter::grayscale(1.0)).finish(),
        );

        let (pixmap, _) = Engine::new(EngineOptions::default())
            .rasterize(&scene, &RasterizeOptions::default())
            .unwrap();

        let rgba = |x, y| {
            let pixel = pixmap.pixel(x, y).unwrap();
            (pixel.red(), pixel.green(), pixel.blue(), pixel.alpha())
        };

        assert_eq!(rgba(5, 5), (255, 0, 0, 255));
        // luminance of red (linear RGB) as an sRGB gray
        assert_eq!(rgba(30, 25), (127, 127, 127, 255));
    }

    #[test]
    fn keeps_backdrop_edges_solid() {
        // a change of color reveals any transparency in the backdrop layer
        let cases = [
            // margins covered by a ring of mirrored copies
            ((40, 30), Filter::blur(3.0)),
            // margins wider than the node
            ((8, 6), Filter::blur(10.0)),
        ];

        for ((width, height), blur) in cases {
            let mut scene = Scene::new(Row::new().padding(10).background(BLUE).finish());
            scene.append_child(
                scene.root_id(),
                Block::new()
                    .size((width, height))
                    .backdrop_fx([blur, Filter::invert(1.0)])
                    .finish(),
            );

            let scale = 1.3;
            let (pixmap, _) = Engine::new(EngineOptions::default())
                .rasterize(&scene, &RasterizeOptions::default().scale(scale))
                .unwrap();

            assert_uniform(&pixmap, (10.0, 10.0, width as f32, height as f32), scale);
        }
    }
}
