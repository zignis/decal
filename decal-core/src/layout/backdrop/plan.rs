use crate::{
    layout::{
        Bounds,
        LaidOutNode,
        Node,
    },
    primitives::Size,
    svg::Iri,
    utils::IsDefault,
};

/// The minimum distance the backdrop extends past the edges of a node so that
/// anti-aliased edges sample the backdrop instead of the wrapped pattern.
const MIN_MARGIN: f32 = 2.0;

/// A node on the path from a backdrop root to a node with the backdrop.
#[derive(Debug)]
pub(super) struct Level {
    /// The id of the node.
    pub(super) id: usize,
    /// The number of children painted before the next node on the path.
    pub(super) preceding: usize,
    /// The area seen through the node with the backdrop.
    pub(super) area: Bounds,
}

/// Defines how the backdrop of a node is drawn.
#[derive(Debug)]
pub(super) struct Plan {
    /// The levels from the backdrop root to the parent of the node.
    pub(super) levels: Vec<Level>,
    /// Maps the local space of backdrop root to local space of node.
    pub(super) inverse: usvg::Transform,
    /// The area covered by the backdrop.
    pub(super) region: usvg::Rect,
    /// Whether the edges of the backdrop are mirrored.
    pub(super) mirror: bool,
    /// The pattern filling the backdrop layer once drawn.
    pub(super) pattern: Option<Iri>,
}

/// Plans the backdrop of a node.
///
/// `ancestors` holds the ids of the ancestors of the node starting at the scene
/// root.
///
/// Returns `None` if the node does not draw a backdrop.
pub(super) fn plan_node(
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
