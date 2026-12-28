pub(crate) static VALID_NODES: &[&str] = &[
    "Scene", "Snippet", "Block", "Flex", "Column", "Row", "Grid", "Text", "Image", "Path",
];

/// These nodes cannot contain children.
pub(crate) static ATOMIC_NODES: &[&str] = &["Text", "Image", "Path"];
