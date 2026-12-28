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

pub(crate) const ROOT_ID: usize = 0;

// rough avg len of a node
const NODE_LEN: usize = 128;
// rough avg len of a glyph outline of a byte of text
const TEXT_BYTE_LEN: usize = 512;

/// A tree of nodes describing an image.
///
/// # Note
/// Scenes are stateless; so they can be rendered multiple times by many
/// engines, and can shared between threads.
#[derive(Debug, Clone, PartialEq)]
pub struct Scene {
    pub(crate) resources: Resources,
    image_refs: HashSet<String>,
    nodes: Vec<Node>,
}

impl Scene {
    /// Creates a new scene with the given root node.
    pub fn new(root: Node) -> Self {
        Self::with_nodes(vec![root])
    }

    /// Creates a scene from its nodes (first one is the root node).
    #[cfg(feature = "serde")]
    fn from_nodes(mut nodes: Vec<Node>) -> Self {
        cascade_typography(&mut nodes, &Typography::default());
        Self::with_nodes(nodes)
    }

    #[cfg(test)]
    pub(crate) fn empty() -> Self {
        Self::with_nodes(Vec::new())
    }

    /// Creates a scene that owns the resources and images of its nodes.
    fn with_nodes(nodes: Vec<Node>) -> Self {
        let mut resources = Resources::default();
        let mut image_refs = HashSet::new();

        for node in &nodes {
            register_node(node, &mut resources, &mut image_refs);
        }

        Self {
            resources,
            nodes,
            image_refs,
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
        child.inherit(&self.node(parent_id).typography);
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
        cascade_typography(&mut scene.nodes, parent_typography);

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
///
/// `parent_typography` is the typography of the parent of the root.
fn cascade_typography(nodes: &mut [Node], parent_typography: &Typography) {
    nodes[ROOT_ID].inherit(parent_typography);

    // every node comes before its children
    for id in 0..nodes.len() {
        let (parents, descendants) = nodes.split_at_mut(id + 1);
        let parent = &parents[id];

        for child_id in &parent.children {
            descendants[child_id - parents.len()].inherit(&parent.typography);
        }
    }
}

#[cfg(feature = "serde")]
mod json {
    use super::Scene;
    use crate::{
        json::{
            schema::impl_schema,
            with_path,
        },
        layout::{
            NodeSeed,
            write_nodes,
        },
    };
    use serde::{
        Deserialize,
        Deserializer,
        Serialize,
        Serializer,
        de::DeserializeSeed,
    };
    use serde_path_to_error::{
        Segment,
        Track,
    };

    /// Writes the scene as a tree of nodes.
    impl Serialize for Scene {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            write_nodes(self.nodes(), serializer)
        }
    }

    /// Reads a scene from a tree of nodes.
    impl<'de> Deserialize<'de> for Scene {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            let mut nodes = Vec::new();
            let mut track = Track::new();

            NodeSeed(&mut nodes)
                .deserialize(serde_path_to_error::Deserializer::new(
                    deserializer,
                    &mut track,
                ))
                .map_err(|error| {
                    let path = track.path();
                    // errors of the root node and of invalid keys have no path
                    match path.iter().next_back() {
                        None | Some(Segment::Unknown) => error,
                        Some(_) => with_path(&path.to_string(), error),
                    }
                })?;

            Ok(Self::from_nodes(nodes))
        }
    }

    impl_schema!("Scene" [] Scene, |generator| {
        generator.subschema_for::<crate::layout::NodeTree>()
    });

    #[cfg(test)]
    mod tests {
        use super::*;
        use hashbrown::HashSet;
        use serde_json::json;

        // places of all images are known after a scene is read so that the engine can
        // fetch them.
        #[test]
        fn images_of_a_scene_are_known() {
            let images = HashSet::from(["a.png".to_string()]);

            for json in [
                json!({ "type": "image", "source": "a.png", "size": 8 }),
                json!({ "type": "row", "background": { "type": "image", "source": "a.png" } }),
                json!({ "type": "row", "border": { "type": "image", "source": "a.png" } }),
                json!({ "type": "row", "color": { "type": "image", "source": "a.png" } }),
                json!({
                    "type": "text",
                    "content": "",
                    "stencil": { "type": "image", "source": "a.png" },
                }),
                json!({
                    "type": "text",
                    "content": { "content": "a", "color": { "type": "image", "source": "a.png" } },
                }),
                json!({ "type": "path", "data": "", "fill": { "type": "image", "source": "a.png" } }),
                json!({ "type": "path", "data": "", "stroke": { "type": "image", "source": "a.png" } }),
                json!({ "type": "row", "fx": { "primitives": [{ "type": "image", "href": "a.png" }] } }),
                json!({
                    "type": "row",
                    "backdrop_fx": { "primitives": [{ "type": "image", "href": "a.png" }] },
                }),
            ] {
                let scene: Scene = serde_json::from_value(json.clone()).unwrap();
                assert_eq!(scene.image_refs, images, "{json}");
            }
        }
    }
}
