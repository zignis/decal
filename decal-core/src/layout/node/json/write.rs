use super::{
    CHILDREN,
    CONTENT,
    DATA,
    DISPLAY,
    FLEX_DIRECTION,
    HIDDEN,
    INTRINSIC_SIZE,
    NodeType,
    REVERSED,
    options::fixed_size,
};
use crate::{
    builders::SpanRef,
    json::{
        List,
        Number,
        Properties,
        Shorthand,
        TYPE,
    },
    layout::{
        Appearance,
        ImageMeta,
        LayoutStyle,
        Node,
        NodeKind,
        PathMeta,
        ROOT_ID,
        TextMeta,
        Typography,
    },
    primitives::{
        Display,
        FlexDirection,
        Length,
        Size,
    },
};
use serde::{
    Serialize,
    Serializer,
    ser::{
        Error,
        SerializeMap,
    },
};

/// Writes the nodes of a scene as a tree.
pub(crate) fn write_nodes<S>(nodes: &[Node], serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    let tree = Tree {
        nodes,
        style: LayoutStyle::default(),
        visual: Appearance::default(),
    };
    let root = NodeRef {
        tree: &tree,
        id: ROOT_ID,
        inherited: &Typography::default(),
    };

    root.serialize(serializer)
}

/// The nodes of a scene with the default values that are left out.
struct Tree<'a> {
    nodes: &'a [Node],
    style: LayoutStyle,
    visual: Appearance,
}

/// A node with the typography of its parent.
struct NodeRef<'a> {
    tree: &'a Tree<'a>,
    id: usize,
    inherited: &'a Typography,
}

impl Serialize for NodeRef<'_> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let node = &self.tree.nodes[self.id];
        let node_type = NodeType::from(&node.kind);
        let mut object = serializer.serialize_map(None)?;

        object.serialize_entry(TYPE, &node_type)?;

        match &node.kind {
            NodeKind::Text(meta) => write_text(meta, &node.typography, &mut object)?,
            NodeKind::Image(meta) => write_image(meta, node.style.size, &mut object)?,
            NodeKind::Path(meta) => write_path(meta, &mut object)?,
            _ => {}
        }

        write_layout(node_type, &node.style, &mut object)?;
        node.style.write(&self.tree.style, &mut object)?;
        node.visual.write(&self.tree.visual, &mut object)?;
        // inherited values are not repeated
        node.typography.write(self.inherited, &mut object)?;

        if !node.children.is_empty() {
            let children = ChildrenRef {
                tree: self.tree,
                ids: &node.children,
                inherited: &node.typography,
            };
            object.serialize_entry(CHILDREN, &children)?;
        }

        object.end()
    }
}

/// The children of a node.
struct ChildrenRef<'a> {
    tree: &'a Tree<'a>,
    ids: &'a [usize],
    inherited: &'a Typography,
}

impl Serialize for ChildrenRef<'_> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.collect_seq(self.ids.iter().map(|&id| NodeRef {
            tree: self.tree,
            id,
            inherited: self.inherited,
        }))
    }
}

/// Writes how the children of a node are laid out.
fn write_layout<M>(node_type: NodeType, style: &LayoutStyle, object: &mut M) -> Result<(), M::Error>
where
    M: SerializeMap,
{
    if style.display == Display::None {
        object.serialize_entry(HIDDEN, &true)?;
    } else if style.display != node_type.display() {
        object.serialize_entry(DISPLAY, &style.display)?;
    }

    if style.flex_direction == node_type.flex_direction() {
        return Ok(());
    }

    match style.flex_direction {
        FlexDirection::RowReverse | FlexDirection::ColumnReverse
            if !node_type.has_key(FLEX_DIRECTION) =>
        {
            object.serialize_entry(REVERSED, &true)
        }

        direction => object.serialize_entry(FLEX_DIRECTION, &direction),
    }
}

fn write_text<M>(meta: &TextMeta, typography: &Typography, object: &mut M) -> Result<(), M::Error>
where
    M: SerializeMap,
{
    let spans = meta
        .spans
        .iter()
        .map(|span| SpanRef { span, typography })
        .collect();

    object.serialize_entry(CONTENT, &List(spans))?;
    meta.write(&TextMeta::default(), object)
}

fn write_image<M>(meta: &ImageMeta, size: Size<Length>, object: &mut M) -> Result<(), M::Error>
where
    M: SerializeMap,
{
    let intrinsic_size = [meta.width, meta.height];

    if fixed_size(size) != Some(intrinsic_size) {
        object.serialize_entry(INTRINSIC_SIZE, &Shorthand(intrinsic_size.map(Number)))?;
    }

    meta.write(&ImageMeta::default(), object)
}

fn write_path<M>(meta: &PathMeta, object: &mut M) -> Result<(), M::Error>
where
    M: SerializeMap,
{
    let data = meta.path_data().map_err(Error::custom)?;
    object.serialize_entry(DATA, &data)?;
    meta.write(&PathMeta::default(), object)
}
