use super::{
    CHILDREN,
    NodeType,
    SCHEMA,
    options::NodeOptions,
};
use crate::{
    builders::NodeData,
    json::{
        Key,
        Keys,
        Properties,
        Strict,
        TYPE,
    },
    layout::{
        Node,
        NodeKind,
    },
};
use serde::{
    Deserializer,
    de::{
        DeserializeSeed,
        Error,
        MapAccess,
        SeqAccess,
        Visitor,
    },
};
use std::fmt::Formatter;

/// Reads a node and its descendants into a list with every node before its
/// children. Its value is the index of the node.
pub(crate) struct NodeSeed<'a>(pub(crate) &'a mut Vec<Node>);

impl<'de> DeserializeSeed<'de> for NodeSeed<'_> {
    type Value = usize;

    fn deserialize<D>(self, deserializer: D) -> Result<usize, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for NodeSeed<'_> {
    type Value = usize;

    fn expecting(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("a node object")
    }

    fn visit_map<A>(self, mut object: A) -> Result<usize, A::Error>
    where
        A: MapAccess<'de>,
    {
        let Self(nodes) = self;
        let id = nodes.len();

        nodes.push(Node::new(NodeKind::Block, NodeData::default()));

        let mut node_type: Option<NodeType> = None;
        let mut options = NodeOptions::default();
        let mut keys = Keys::default();

        while let Some(Key(key)) = object.next_key()? {
            if let Some(node_type) = node_type
                && !node_type.has_key(&key)
            {
                return Err(keys.unknown(node_type, &key));
            }

            if key == TYPE {
                keys.add(TYPE)?;
                let Strict(new): Strict<NodeType> = object.next_value()?;

                for key in keys.names() {
                    if !new.has_key(key) {
                        return Err(keys.unknown(new, key));
                    }
                }

                node_type = Some(new);
            } else if key == CHILDREN {
                keys.add(CHILDREN)?;
                nodes[id].children = object.next_value_seed(ChildrenSeed(nodes))?;
            } else if key == SCHEMA {
                keys.add(SCHEMA)?;
                object.next_value::<Option<String>>()?;
            } else {
                let node = &mut nodes[id];
                let is_read = node.style.read(&key, &mut object, &mut keys)?
                    || node.visual.read(&key, &mut object, &mut keys)?
                    || node.typography.read(&key, &mut object, &mut keys)?
                    || options.read(&key, &mut object, &mut keys)?
                    || options.text.read(&key, &mut object, &mut keys)?
                    || options.image.read(&key, &mut object, &mut keys)?
                    || options.path.read(&key, &mut object, &mut keys)?;

                if !is_read {
                    return Err(keys.unknown("node", &key));
                }
            }
        }

        let node_type = node_type.ok_or_else(|| A::Error::missing_field(TYPE))?;
        keys.check_required(node_type.required())?;
        options.apply(node_type, &mut nodes[id])?;

        Ok(id)
    }
}

/// Reads the children of a node or a single child. Its value is the indices of
/// the children.
struct ChildrenSeed<'a>(&'a mut Vec<Node>);

impl<'de> DeserializeSeed<'de> for ChildrenSeed<'_> {
    type Value = Vec<usize>;

    fn deserialize<D>(self, deserializer: D) -> Result<Vec<usize>, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for ChildrenSeed<'_> {
    type Value = Vec<usize>;

    fn expecting(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("a node object or a list of nodes")
    }

    fn visit_unit<E>(self) -> Result<Vec<usize>, E> {
        Ok(Vec::new())
    }

    fn visit_map<A>(self, object: A) -> Result<Vec<usize>, A::Error>
    where
        A: MapAccess<'de>,
    {
        Ok(vec![NodeSeed(self.0).visit_map(object)?])
    }

    fn visit_seq<A>(self, mut list: A) -> Result<Vec<usize>, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let mut ids = Vec::new();

        while let Some(id) = list.next_element_seed(NodeSeed(&mut *self.0))? {
            ids.push(id);
        }

        Ok(ids)
    }
}
