use crate::{
    layout::{
        Node,
        NodeId,
        NodeKind,
        Typography,
    },
    svg::Resources,
};
use hashbrown::HashSet;
use smallvec::SmallVec;

pub(crate) const ROOT_ID: usize = 0;
const INLINE_FRAG_CASCADE: usize = 16;

// rough avg len of a node
const NODE_LEN: usize = 128;
// rough avg len of a glyph outline of a byte of text
const TEXT_BYTE_LEN: usize = 512;

/// A tree of nodes describing an image.
///
/// # Note
/// Scenes are stateless; so they can be rendered multiple times by many
/// engines, and can shared between threads.
#[derive(Debug, Clone)]
pub struct Scene {
    pub(crate) resources: Resources,
    pub(crate) image_refs: HashSet<String>,
    nodes: Vec<Node>,
}

impl Scene {
    /// Creates a new scene with the given root node.
    pub fn new(root: Node) -> Self {
        let mut resources = Resources::default();
        let mut image_refs = HashSet::new();
        register_node(&root, &mut resources, &mut image_refs);

        Self {
            resources,
            nodes: vec![root],
            image_refs,
        }
    }

    #[cfg(test)]
    pub(crate) fn empty() -> Self {
        Self {
            resources: Resources::default(),
            nodes: Vec::new(),
            image_refs: HashSet::new(),
        }
    }

    /// Returns the [`NodeId`] of the root node.
    pub fn root_id(&self) -> NodeId {
        ROOT_ID.into()
    }

    /// Returns the total number of nodes in the scene.
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Returns the nodes of the scene, indexed by id.
    pub(crate) fn nodes(&self) -> &[Node] {
        &self.nodes
    }

    /// Appends a child node to the scene under the given parent node.
    ///
    /// # Panics
    ///
    /// If the parent node is atomic and cannot contain children.
    pub fn append_child(&mut self, parent_id: NodeId, mut child: Node) -> NodeId {
        self.assert_non_atomic(parent_id);
        let parent = self.node(parent_id);
        child.typography.cascade_from(&parent.typography);

        if let NodeKind::Text(ref mut meta) = child.kind {
            meta.inherit(&child.typography);
        }

        register_node(&child, &mut self.resources, &mut self.image_refs);

        let child_id = self.nodes.len();
        self.nodes.push(child);
        self.node_mut(parent_id).children.push(child_id);

        child_id.into()
    }

    /// Appends an entire scene as a subtree to the current scene under the
    /// given parent node.
    ///
    /// All node indices and typography cascades are adjusted accordingly.
    pub fn append_scene(&mut self, parent_id: NodeId, mut scene: Scene) {
        if scene.nodes.is_empty() {
            return;
        }

        self.assert_non_atomic(parent_id);

        let parent_typography = &self.node(parent_id).typography;
        cascade_typography_subtree(&mut scene.nodes, parent_typography);

        let root_id = self.nodes.len(); // scene root node
        self.nodes.reserve(scene.nodes.len()); // pre-allocation
        self.node_mut(parent_id).children.push(root_id);

        for mut node in scene.nodes {
            // update child indices after adding them to main arena
            for child_id in &mut node.children {
                *child_id += root_id;
            }

            for resource in &node.resources {
                self.resources.get_or_add_resource(resource.clone());
            }

            self.nodes.push(node);
        }

        self.image_refs.extend(scene.image_refs);
    }

    /// Returns the list of external image URLs present in this scene.
    #[cfg(fetch_any)]
    pub(crate) fn image_refs(&self) -> &HashSet<String> {
        &self.image_refs
    }

    /// Estimates the rough length of the SVG output of this scene.
    pub(crate) fn estimate_svg_len(&self) -> usize {
        self.nodes
            .iter()
            .map(|node| match &node.kind {
                NodeKind::Text(meta) => NODE_LEN + meta.text_len() * TEXT_BYTE_LEN,
                _ => NODE_LEN,
            })
            .sum()
    }

    /// Panics if the node with the given `id` is atomic (cannot have children).
    ///
    /// Note: This is a safety check. The macro should prevent adding children
    /// to atomic nodes at compile time.
    fn assert_non_atomic(&self, id: NodeId) {
        assert!(
            !self.node(id).kind.is_atomic(),
            "node with id {id} is atomic and cannot contain children"
        );
    }

    /// Returns the node with the given id.
    fn node(&self, id: impl Into<usize>) -> &Node {
        &self.nodes[id.into()]
    }

    /// Returns a mutable ref to the node with the given id.
    fn node_mut(&mut self, id: impl Into<usize>) -> &mut Node {
        &mut self.nodes[id.into()]
    }
}

/// Registers the resources and external images referenced by a node.
fn register_node(node: &Node, resources: &mut Resources, image_refs: &mut HashSet<String>) {
    if let NodeKind::Image(ref meta) = node.kind
        && let Some(href) = meta.source.as_href()
    {
        image_refs.insert(href.to_string());
    }

    for resource in &node.resources {
        resources.get_or_add_resource(resource.clone());
        image_refs.extend(resource.image_refs());
    }

    // backdrop filters become resources when they are drawn
    image_refs.extend(node.visual.backdrop_filter.image_refs());
}

/// Cascades typography values through a subtree rooted at the first node.
fn cascade_typography_subtree(nodes: &mut [Node], parent_typography: &Typography) {
    let mut stack: SmallVec<[(usize, Typography); INLINE_FRAG_CASCADE]> = SmallVec::new();
    stack.push((ROOT_ID, parent_typography.clone()));

    while let Some((idx, mut parent)) = stack.pop() {
        let node = &mut nodes[idx];
        node.typography.cascade_from(&parent);

        if let NodeKind::Text(ref mut meta) = node.kind {
            meta.typography(node.typography.clone());
        }

        if !node.children.is_empty() {
            parent = node.typography.clone();
        }

        for &child in &node.children {
            stack.push((child, parent.clone()));
        }
    }
}
