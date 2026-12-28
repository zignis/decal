use super::{
    CHILDREN,
    NodeType,
    SCHEMA,
    options::NodeOptions,
};
use crate::{
    json::{
        List,
        ObjectSchema,
        Properties,
        schema::impl_schema,
    },
    layout::{
        Appearance,
        ImageMeta,
        LayoutStyle,
        PathMeta,
        TextMeta,
        Typography,
    },
};
use strum::VariantArray;

/// A node with its children.
pub(crate) struct NodeTree;

impl_schema!("Node" [] NodeTree, |generator| {
    let mut children = generator.subschema_for::<Option<List<Self>>>();
    children.insert("description".to_string(), "The children of the node or a single child.".into());

    let mut nodes = Vec::new();

    for &node_type in NodeType::VARIANTS {
        nodes.push(node_object(node_type, generator));
    }

    // children are not a part of the types so that they are checked once
    json_schema!({
        "description": "A node of a scene.",
        "type": "object",
        "properties": { CHILDREN: children },
        "oneOf": nodes,
    })
});

/// Returns the schema of the nodes with a type.
fn node_object(node_type: NodeType, generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
    let mut object = ObjectSchema::with_type(&node_type.to_string(), generator);
    object.insert(CHILDREN, true.into());
    object.add::<String>(SCHEMA, "The URL of the JSON schema.", false);

    LayoutStyle::default().schema(&mut object);
    Appearance::default().schema(&mut object);
    Typography::default().schema(&mut object);
    TextMeta::default().schema(&mut object);
    ImageMeta::default().schema(&mut object);
    PathMeta::default().schema(&mut object);
    NodeOptions::default().schema(&mut object);

    object.retain(|key| node_type.has_key(key));
    object.finish(&format!("{node_type:?}"))
}
