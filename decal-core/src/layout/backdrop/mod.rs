use crate::{
    error::VectorizeError,
    layout::{
        Bounds,
        LaidOutNode,
        LaidOutScene,
        ROOT_ID,
        RenderContext,
    },
    primitives::{
        Size,
        write_matrix,
    },
    svg::{
        ClipPath,
        Fragment,
        Iri,
        ResourceIri,
    },
    utils::{
        ElementWriter,
        IsDefault,
    },
};
use hashbrown::HashMap;
use pattern::backdrop_pattern;
use plan::{
    Level,
    Plan,
    plan_node,
};
use std::fmt::Write;

mod pattern;
mod plan;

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

        if !node.node.is_drawn() || node.is_collapsed() {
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
                .attr("clip-path", (clip.iri().url(),))?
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

        if !node.node.is_painted() || node.is_collapsed() || !self.bounds[id].intersects(area) {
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
        let size = Size::from_taffy(scene.node(ROOT_ID).layout.size);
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

        for (idx, node) in cases.into_iter().enumerate() {
            let mut scene = Scene::new(Row::new().finish());
            scene.append_child(scene.root_id(), node);
            assert!(plan(&scene).is_none(), "case {idx}");
        }

        // nothing is painted behind the scene root
        let scene = Scene::new(panel().backdrop_fx(filter()).finish());
        assert!(plan(&scene).is_none());

        // nothing painted inside a group seen edge-on
        let mut scene = Scene::new(Row::new().finish());
        let group = Row::new()
            .opacity(0.5)
            .transform(Transform::new().rotate_y(90.0))
            .finish();
        let group = scene.append_child(scene.root_id(), group);
        scene.append_child(group, panel().backdrop_fx(filter()).finish());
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
